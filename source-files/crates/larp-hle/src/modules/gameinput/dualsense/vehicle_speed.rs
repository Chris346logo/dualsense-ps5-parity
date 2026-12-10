//! DualSense throttle governor at Scarlett's vehicle-driving action, after native input handling.
use std::cell::RefCell;
use std::time::{Duration, Instant};

use super::{Gate, Lookup, PLAYER_VEHICLE, PRODUCER_GATE, at, throttle};
use std::sync::OnceLock;

const DRIVE_CALL: usize = 0x381_e39f;
const DRIVE: usize = 0x381_fd30;
const LOCAL_PLAYER: usize = 0xab5_6e38;
const DRIVER: usize = 0x4eb_3750;
const TARGET_COMPONENT: usize = 0x4db_7a10;
const PHYSICS_COMPONENT: usize = 0x50b_b780;
const VELOCITY: usize = 0x4e4_0a00;
const EXPECTED_CALL: [u8; 5] = [0xe8, 0x8c, 0x19, 0, 0];

type Drive = extern "system" fn(usize, usize, f32, f32, *mut f32, *mut f32, *mut f32);
type Velocity = extern "system" fn(usize, *mut Vector);

#[repr(C, align(16))]
struct Vector([f32; 4]);

struct Settings {
    enabled: bool,
    diagnostics: bool,
}

static SETTINGS: OnceLock<Settings> = OnceLock::new();

#[derive(Default)]
struct Governor {
    engagement: Option<(u32, Instant)>,
    integral: f32,
    output: f32,
    logged: Option<(u32, &'static str, Instant)>,
}

impl Governor {
    fn reset(&mut self) {
        self.engagement = None;
        self.integral = 0.0;
        self.output = 0.0;
    }

    fn step(&mut self, vehicle: u32, now: Instant, speed: f32, target: f32) -> f32 {
        let dt = self.engagement.and_then(|(key, last)| {
            let elapsed = now.saturating_duration_since(last).as_secs_f32();
            (key == vehicle && elapsed <= 0.25).then_some(elapsed)
        });
        if dt.is_none() {
            self.reset();
        }
        self.engagement = Some((vehicle, now));
        let dt = dt.unwrap_or(1.0 / 60.0).min(0.05);
        let error = target - speed;
        if error < 0.0 {
            self.integral = (self.integral + 0.12 * error * dt).max(0.0);
            self.output = 0.0;
        } else {
            let proportional = 0.24 * error;
            let demand = proportional + self.integral;
            let upper = (self.output + 4.0 * dt).min(1.0);
            if demand < upper {
                self.integral = (self.integral + 0.12 * error * dt).min(1.0);
            }
            self.output = (proportional + self.integral).clamp(0.0, upper);
        }
        self.output
    }
}

thread_local! {
    static GOVERNOR: RefCell<Governor> = RefCell::new(Governor::default());
}

fn valid_target(speed: f32) -> Option<f32> {
    (speed.is_finite() && speed > 0.0 && speed < 180.0).then_some(speed)
}

/// This call site supplies pointers to its own live drive-state and output slots.
/// The additional title lookups run on that same thread using the active vehicle ID.
extern "system" fn drive(
    state: usize,
    controls: usize,
    acceleration: f32,
    braking: f32,
    gas: *mut f32,
    brake: *mut f32,
    auxiliary: *mut f32,
) {
    at::<Drive>(DRIVE)(
        state,
        controls,
        acceleration,
        braking,
        gas,
        brake,
        auxiliary,
    );
    // SAFETY: Installed on the fingerprinted call above. The original accepted
    // these same inputs and the caller's output slots are still live.
    unsafe { govern(state, controls, acceleration, braking, gas, brake) };
}

unsafe fn govern(
    state: usize,
    controls: usize,
    acceleration: f32,
    braking: f32,
    gas: *mut f32,
    brake: *const f32,
) {
    let Some(settings) = SETTINGS.get() else {
        return;
    };
    // SAFETY: The driving call provides the state and its live tagged vehicle
    // link. The title itself uses this chain in the original driving routine.
    let sample = unsafe {
        (|| {
            if !super::super::active()
                || state == 0
                || controls == 0
                || gas.is_null()
                || brake.is_null()
            {
                return None;
            }
            let link = *((state + 8) as *const usize);
            if link == 0 {
                return None;
            }
            let vehicle = *((link + 8) as *const usize) & !0xf;
            let player = *(at::<*const usize>(LOCAL_PLAYER));
            if vehicle == 0 || player == 0 {
                return None;
            }
            let player_id = *((player + 0x9c) as *const u32);
            let holder = at::<Lookup>(PLAYER_VEHICLE)(player_id);
            if holder == 0
                || *((holder + 0x10) as *const u8) & 0x20 == 0
                || *((holder + 0x898) as *const usize) != vehicle
            {
                return None;
            }
            let id = *((vehicle + 0x9c) as *const u32);
            let class = *((vehicle + 0xfa) as *const u8);
            let driver = at::<Lookup>(DRIVER)(id);
            if driver != player || at::<Gate>(PRODUCER_GATE)(player_id, id as u64, class) == 0 {
                return None;
            }
            let r2 = throttle();
            let allowed = (0.0..=1.0).contains(&acceleration)
                && acceleration > 0.0
                && braking.is_finite()
                && braking <= 0.0
                && (0.0..=1.0).contains(&*gas)
                && *gas > 0.0
                && *brake == 0.0
                && *((controls + 0x44) as *const u8) == 0;
            if !settings.diagnostics && (!allowed || r2 < 0.70) {
                return None;
            }
            let component = at::<Lookup>(TARGET_COMPONENT)(id);
            let target = (component != 0).then(|| *((component + 0x470) as *const f32));
            let physics = at::<Lookup>(PHYSICS_COMPONENT)(id);
            let speed = (physics != 0)
                .then(|| {
                    let mut velocity = Vector([f32::NAN; 4]);
                    at::<Velocity>(VELOCITY)(physics, &mut velocity);
                    velocity.0[0].hypot(velocity.0[1])
                })
                .filter(|value| value.is_finite() && *value < 210.0);
            Some((id, r2, allowed, target, speed))
        })()
    };

    GOVERNOR.with(|governor| {
        let mut governor = governor.borrow_mut();
        let Some((id, r2, allowed, target, speed)) = sample else {
            governor.reset();
            return;
        };
        let now = Instant::now();
        let valid = target.and_then(valid_target).zip(speed);
        let (mode, command) = if !settings.enabled {
            ("disabled", None)
        } else if !allowed || r2 < 0.70 {
            ("pass-through", None)
        } else if let Some((target, speed)) = valid {
            if r2 >= 0.88 {
                ("kickdown", Some(1.0))
            } else {
                // Preserve stricter native acceleration commands and all brake outputs.
                let cap = governor.step(id, now, speed, target);
                ("governing", Some(cap.min(unsafe { *gas })))
            }
        } else {
            ("target unavailable", None)
        };
        if mode != "governing" {
            governor.reset();
        }
        if let Some(command) = command {
            // SAFETY: The original routine writes this caller-owned slot.
            unsafe { *gas = command };
        }
        if settings.diagnostics
            && !governor.logged.is_some_and(|(key, previous, time)| {
                key == id && mode == previous && now.duration_since(time) < Duration::from_secs(1)
            })
        {
            governor.logged = Some((id, mode, now));
            tracing::info!(vehicle_id = id, r2, acceleration, braking, target = ?target,
                speed = ?speed, command = ?command, mode, "R2 speed limiter sample");
        }
    });
}

/// Install only after the shared notch has verified its own build-specific call.
pub(super) unsafe fn install(base: usize) {
    let settings = SETTINGS.get_or_init(|| Settings {
        enabled: std::env::var("LARP_DS_SPEED_LIMITER").as_deref() != Ok("0"),
        diagnostics: std::env::var("LARP_DS_SPEED_DIAGNOSTICS").as_deref() == Ok("1"),
    });
    if !settings.enabled && !settings.diagnostics {
        return;
    }
    match unsafe {
        larp_loader::call_site(
            base + DRIVE_CALL,
            &EXPECTED_CALL,
            drive as *const () as usize,
        )
    } {
        Ok(()) => tracing::info!(
            enabled = settings.enabled,
            diagnostics = settings.diagnostics,
            "R2 speed limiter: scoped vehicle acceleration hook installed"
        ),
        Err(error) => tracing::warn!(%error, "R2 speed limiter: vehicle hook unavailable"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn governor_slews_and_cuts_immediately_on_overspeed() {
        let now = Instant::now();
        let mut governor = Governor::default();
        let first = governor.step(7, now, 0.0, 20.0);
        assert!(first > 0.0 && first < 0.1);
        assert!(governor.step(7, now + Duration::from_millis(16), 0.0, 20.0) > first);
        assert_eq!(
            governor.step(7, now + Duration::from_millis(32), 21.0, 20.0),
            0.0
        );
        assert_eq!(
            governor.step(8, now + Duration::from_millis(48), 0.0, 20.0),
            first
        );
    }

    #[test]
    fn invalid_target_falls_through() {
        for value in [0.0, -1.0, f32::MAX, f32::NAN, f32::INFINITY] {
            assert!(valid_target(value).is_none());
        }
        assert_eq!(valid_target(15.0), Some(15.0));
    }

    #[test]
    fn call_signature_reaches_driving_routine() {
        let rel = i32::from_le_bytes(EXPECTED_CALL[1..].try_into().unwrap());
        assert_eq!((DRIVE_CALL + 5).wrapping_add_signed(rel as isize), DRIVE);
    }
}
