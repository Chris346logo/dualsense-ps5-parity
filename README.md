# DualSense PS5 Parity for LARP

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)

**DualSense PS5 Parity** is a patch for the CNF fork of LARP that makes a
DualSense behave in GTA VI exactly as it does on a PS5: adaptive triggers,
haptics, rumble, the controller speaker, the light bar and the touchpad. It also
adds PS5 save support and the PS5 build's own button icons.

**This is not a performance mod.** It changes nothing about rendering, frame
rate or graphics. It only changes how the controller behaves, plus PS5 saves.

**This repository contains no game files, code or assets.** You need your own
copy of the game. It is not affiliated with or endorsed by the game's
developer or publisher, or by Sony.

---

## Features

### DualSense

| Feature | What you get |
|---|---|
| **Adaptive triggers** | The PS5 build's own trigger effects. All 26 effects captured from a real PS5 match byte for byte |
| **R2 throttle notch** | The bump at 70% of R2 in cars, ported from the PS5 build's vehicle code |
| **Adaptive Speed Limiter** | Hold R2 at the notch and the car keeps to a sensible speed for the road, as on the PS5: the game's own road speed and speed control, switched on by the PS5 build's gate. Press past the notch for full throttle; it comes back 1.75 s after a kickdown or brake, as the PS5 does |
| **Controller speaker** | The phone, calls and the police radio come out of the controller's speaker and your TV or speakers at the same time, as on the PS5 (USB): the PS5 build's own "Pad" audio group and routing |
| **Haptics** | The PS5's haptics at the PS5's gain, using the PS5 build's engine and vehicle haptic settings, band-limited as the PS5 sends them |
| **Rumble** | The PS5's motor levels: sparse in cars, spikes in crashes, none on guns |
| **Light bar** | Off until the game sets it (police pursuit), with only the player 1 LED lit |
| **Touchpad / Create** | Clicking the touchpad opens the map; on the map, one finger pans and two fingers pinch-zoom; Create does nothing in game |
| **Button icons** | The PS5 build's own button icons (its `input_icons` movie, from the PS5's files) and its DualSense picture on the Controls page |

### Saves

| Feature | What you get |
|---|---|
| **PS5 saves** | Decrypted PS5 saves (for example, extracted with Garlic Saves) show up under Load Game. Moved with **VI Save Transfer**, a small Windows app included in the release |

The map's touchpad gestures are read from SDL's touchpad events, so they work with
SDL owning the pad and with no HID path at all (`LARP_DS_TOUCHPAD=off/map/on/split`).
The change is in [patches/0001-touchpad-map-gestures-over-sdl.patch](patches/0001-touchpad-map-gestures-over-sdl.patch).

Everything was checked against the PS5 build's code and recordings from a
jailbroken PS5, not tuned by feel.

### VI Save Transfer

<img src="vi-save-transfer/assets/icon.png" width="96" align="right">

A small Windows app (one exe, nothing to install) for moving saves:

- **PS5 to LARP:** lists your decrypted PS5 saves; tick one or more and convert
  them into LARP save slots.
- **LARP to PS5:** turns LARP slots into decrypted PS5 save folders, laid out as
  GarlicTransfer's, for it to encrypt and upload. The save inside is stored
  the way the game itself stores it on the PS5 (encrypted and signed), which
  GarlicSaves needs; slots the game saved under LARP convert too.
- **Save times:** when the game saved each save, in your PC's time zone, in
  12-hour or 24-hour time; click the column to sort newest or oldest first.
- **Options:** the CNF save folder, the decrypted PS5 saves folder and both
  output folders, kept between runs.
- Each save keeps its number when it is free, otherwise it gets the lowest free
  one; nothing is ever overwritten.

Sending a save back to a PS5 with GarlicTransfer's Data Transfer only works
when the PS5 has no GTA VI saves, so delete them there first (keep a backup)
and send every save you want in the same transfer.

---

## How it compares

| Function | PS5 | This patch | Stock CNF |
|---|---|---|---|
| Trigger effects | Game's effects | Same (26/26 byte-exact) | None |
| R2 notch in cars | Yes | Yes | No |
| Adaptive Speed Limiter | Yes | Yes (the PS5's gate, the game's own speed control) | No |
| Haptics | PS5 gain and settings | Same | None |
| Rumble | PS5 motor split | Same | Xbox motor split |
| Controller speaker | Phone, calls, police radio | Same, on the controller and the TV | None |
| Light bar | Off until the game sets it | Same | Blue |
| Touchpad click | Map | Map | Nothing |
| Create button | Console only | Nothing in game | Map |
| Button icons | PlayStation | The PS5 build's own | Xbox |

### Not done yet

- **Bluetooth:** untested. The haptics and the controller speaker play through
  the controller's USB audio, so use a cable.

---

## Requirements

- The CNF release of LARP, both the source (`src.zip`) and the program
  (`larp.zip`) from the same release. Made for commit `67a25de`.
- GTA VI "Xbox Series master" (exe hash `b99f876b…`), your own copy.
- A DualSense or DualSense Edge, connected by USB.
- Visual Studio Build Tools (C++) and Rust, to build.

Tested with a DualSense Edge over USB.

---

## Download

Get the zip from the [Releases](../../releases) page. It holds:

| File | What it is | VirusTotal |
|---|---|---|
| `patch-source-files.zip` | The changed source files; copy them over the CNF source | [Scan](https://www.virustotal.com/gui/file/af6e65289c010458ed73f51a4aa54e58cdf4507e024d03522fd1f7fb28c30e54?nocache=1) |
| `VI-Save-Transfer-1.2.0.zip` | The save transfer app (exe, README, source) | [Scan](https://www.virustotal.com/gui/file/84652a0fad9b082797c97d44051e7bf677517f5355519f690dffad5683c633b7?nocache=1) |
| `GTA6-Controller-Recorder.zip` | The PS5 recording payload the patch was checked against (elf, instructions, source) | [Scan](https://www.virustotal.com/gui/file/81add5be2be3d8a6540c118b430c2eadf3ea695eb61a541659d7ee42700ada72?nocache=1) |

SHA-256:

```
af6e65289c010458ed73f51a4aa54e58cdf4507e024d03522fd1f7fb28c30e54  patch-source-files.zip
84652a0fad9b082797c97d44051e7bf677517f5355519f690dffad5683c633b7  VI-Save-Transfer-1.2.0.zip
81add5be2be3d8a6540c118b430c2eadf3ea695eb61a541659d7ee42700ada72  GTA6-Controller-Recorder.zip
```

The same files are in this repository as plain source:
[`source-files/`](source-files) and [`vi-save-transfer/`](vi-save-transfer) (build it with `cargo build --release`).

---

## Setup

The full one-time setup (build tools, building, launcher settings, Windows
sound, PS5 saves and troubleshooting) is in **[docs/SETUP.md](docs/SETUP.md)**.

In short:

1. Copy everything in `source-files\` into the CNF source folder, replacing files.
2. Build with `cargo build --release -p larp`.
3. Copy `target\release\larp.exe` over `bin\larp.exe` in the CNF folder.
4. In `bin\launch.ps1`, under `$env:LARP_FRAME_RATE = $opt['frame_rate']`, add:

   ```
   $env:LARP_PATCH = "0x28d0d60=31c0c3:ffc9f7c1"
   $env:LARP_PROMPTS = "playstation"
   ```

5. Set the controller's sound device ("Speakers (DualSense …)") to 100% in
   Windows, and keep your normal speakers as the default output.
6. Plug the DualSense in by USB and launch.

The DualSense features turn on by themselves whenever a DualSense is connected.

---

## For developers

The patch is a set of whole files, not a diff. What each part changes:

| Area | Files |
|---|---|
| PS5 saves (`LARP_PATCH`) and the launch hooks | `apps/larp/src/run.rs` |
| PlayStation icons | `crates/larp-core/src/{lib,pad}.rs`, `crates/larp-formats/src/{lib,gfx}.rs`, `crates/larp-game/Cargo.toml`, `crates/larp-game/src/{lib,prompts}.rs`, `crates/larp-game/src/prompts/{font,hook,playstation}.rs`, `crates/larp-game/src/prompts/ps5-input-icons.gfx`, `crates/larp-loader/src/{lib,windows}.rs` |
| DualSense module | `crates/larp-hle/src/modules/gameinput/dualsense/` (mod, haptics, speaker, trigger, notch, limiter, rumble, vehicle, watch) |
| Hooking helpers | `crates/larp-loader/src/detour.rs` (`jump_site`, for the speaker's routing) |
| PS5 controller picture | `crates/larp-gpu/src/texture.rs`, `crates/larp-gpu/src/ps5-controller.bc7.zlib` |
| DualSense hookup | `crates/larp-hle/Cargo.toml`, `crates/larp-hle/src/modules/{gameinput,d3d12x,kernel,lifecycle}.rs`, `crates/larp-hle/src/modules/gameinput/sdl.rs` |
| Lock file | `Cargo.lock` |

The DualSense module goes through SDL, which LARP already uses for pads. Each
file's doc comments name the game addresses it hooks and what the PS5 build
does there. The module has offline tests, including all 26 PS5 trigger
captures. Two environment variables help with bug reports: `LARP_DS_LOG=1`
logs what is sent to the controller (with the speed limiter's state and the
road's target speed), and `LARP_DS_RECORD=1` records the haptics to a WAV
file. `LARP_DS_SPEED_LIMITER=0` turns the Adaptive Speed Limiter and the R2
notch off, as the PS5 menu's setting does. `LARP_DS_SPEAKER=0` turns off only
the controller speaker; those sounds still play on the TV or speakers.

---

## Credits and license

Code this patch is built on or includes:

- **[VIctory](https://github.com/Marvisak/VIctory)**: the compatibility layer
  that LARP is a modified version of.
- **CNF's LARP**: the fork this patch is built on. CNF has not published it on
  GitHub; it is distributed as release packages (the program and its source),
  and this patch targets the build from commit `67a25de`.
- **[Darner](https://github.com/tyr0nsur/Darner)** (GPL-3.0-or-later): the
  PlayStation button icon code (the icon font and the icon movie hook) comes
  from Darner.
- **`@elabi666#0595`'s Linux port of LARP**: the icon support was ported from
  its prompt code.

Used at runtime, not included:

- **[SDL3](https://github.com/libsdl-org/SDL)**: LARP's pad library. The
  DualSense reports go through SDL's own DualSense driver.

Research and testing:

- **DS5Dongle**: its measurement of how the DualSense samples its actuators,
  which sets the haptics' 1.5 kHz limit.
- **`@PB07#3353`**: made the PS5 recordings (haptics, controller state and the full 1.3 controller recording) on
  a jailbroken PS5 (etaHEN) that the patch was checked against. The rest of
  the PS5 reference data came from the PS5 build of the game.
- **`Insel_Affe#5675`**: his [pull request](https://github.com/Chris346logo/dualsense-ps5-parity/pull/1)
  proposed the adaptive speed limiter on R2, which led to 1.2 bringing over
  the PS5's Adaptive Speed Limiter.
- **LarpCity**: its DualSense support was compared against during testing.
- **Garlic Saves**: the tool used to extract decrypted PS5 saves.
- **[alfizari](https://github.com/alfizari/GTA-6-Save-decrypt)**: published
  GTA VI's save encryption (AES key, counter and integrity trailer); VI Save
  Transfer uses those values in its own code.

Licensed under the **GNU General Public License v3.0 or later**, as LARP is.
See [LICENSE](LICENSE).
