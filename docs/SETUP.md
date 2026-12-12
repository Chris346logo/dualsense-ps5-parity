# DualSense PS5 Parity for LARP (CNF)

This package turns the CNF build of LARP into a PS5-style GTA VI. It plays the
Xbox build of the game, but with PS5 saves and the PS5's DualSense behaviour.

| Feature | What you get |
|---|---|
| **PS5 saves** | Your decrypted PS5 saves (for example, extracted with Garlic Saves) show up under Load Game |
| **DualSense icons** | The PS5 build's own button icons in game (its icon movie, from the PS5's files), and its own DualSense picture on the Controls page |
| **Adaptive triggers** | The PS5 build's own trigger effects, including the R2 throttle notch |
| **Adaptive Speed Limiter** | Hold R2 at the notch and the car keeps to the road's speed limit, as on the PS5; it comes back 1.75 s after a kickdown or brake, as the PS5 does |
| **Controller speaker** | The phone, calls and the police radio come out of the controller's speaker and your TV or speakers at the same time, as on the PS5 (USB) |
| **Haptics** | The PS5's haptics, using the PS5 build's engine and vehicle settings |
| **Rumble** | The PS5's motor levels (sparse in cars, spikes in crashes, none on guns) |
| **Light bar** | Off until the game sets it (police pursuit red/blue); only the player 1 LED is lit |
| **Touchpad / Create** | Clicking the touchpad opens the map; Create does nothing in game, as on the PS5 |

Everything was checked against the PS5 build's code and recordings from a real
PS5, not tuned by feel.

**Tested with:** a DualSense Edge plugged in by USB, and GTA VI "Xbox Series
master" (exe hash `b99f876b…`). Bluetooth has not been tested; the haptics play
through the controller's USB audio, so use a cable.

---

## What is in this zip

```
README.md               this file
source-files\           the changed source files; copy them over the CNF source
VI Save Transfer\       the save transfer app (PS5 saves to LARP and back)
```

---

## Setup (one time)

### Step 1: Install the build tools

1. **Visual Studio Build Tools.** Download "Build Tools for Visual Studio" from
   https://visualstudio.microsoft.com/downloads/ (under "Tools for Visual Studio").
   In the installer, tick **"Desktop development with C++"**, install, then reboot.
2. **Rust.** Download `rustup-init.exe` from https://rustup.rs, run it, and press
   Enter to accept the defaults. The source pins the Rust version it needs.
Open a new PowerShell and check that each of these prints a version:

```
rustc --version
cargo --version
```

### Step 2: Get CNF

You need **both** files from the same CNF release:

- `src.zip`: the source code. Extract it to a folder; below this is called the **source folder**.
- `larp.zip`: the program. Extract it somewhere else and run its `configure.cmd`
  once, as CNF's own instructions say. Below this is called the **CNF folder**.

The patch was made for CNF built from commit `67a25de` (the `BUILD.txt` in the
CNF folder shows the commit).

### Step 3: Add the patch to the source

Copy **everything inside `source-files\`** (`apps`, `crates` and `Cargo.lock`)
into the source folder. Say **yes to replace** every file.

Afterwards, this folder must exist:

```
<source folder>\crates\larp-hle\src\modules\gameinput\dualsense\
```

### Step 4: Build

1. Open the source folder in Explorer, type `powershell` in the address bar, and press Enter.
2. Run:

   ```
   cargo build --release -p larp
   ```

3. When it finishes with "Finished `release` profile" and no red `error:` lines,
   copy `<source folder>\target\release\larp.exe` over `<CNF folder>\bin\larp.exe`.

### Step 5: Configure the launcher

Open `<CNF folder>\bin\launch.ps1` in Notepad. Under this line:

```
$env:LARP_FRAME_RATE = $opt['frame_rate']
```

add these two lines, then save the file:

```
$env:LARP_PATCH = "0x28d0d60=31c0c3:ffc9f7c1"
$env:LARP_PROMPTS = "playstation"
```

- `LARP_PATCH` lets the game load the PS5 saves.
- `LARP_PROMPTS` turns on the PlayStation button icons.

The DualSense features need no setting; they switch on whenever a DualSense is connected.

### Step 6: Set up Windows sound

The haptics are sent as audio to the controller. Windows lists the controller as
an output device called **"Speakers (DualSense Wireless Controller)"** (or
"DualSense Edge").

- Set that device's volume to **100%** and make sure it is **not muted**.
  Windows may scale the haptics and the controller speaker with that volume.
- Keep your normal speakers or headphones as the **default** output, so game
  sound doesn't go to the controller.

### Step 7: Play

Plug the DualSense in by USB and launch with `series-x.cmd` (or `series-s.cmd`)
in the CNF folder.

To check that everything is on, open `<CNF folder>\logs\play.log`. Near the top it should show:

```
prompts        PlayStation symbols: hook placed
DualSense: trigger effects and light bar: as on the PS5 while a DualSense is connected
DualSense: connected; the PS5 build's triggers, light bar, rumble and haptics
DualSense: haptics: playing on "Speakers (DualSense ...)"
DualSense: speaker: the PS5's Pad group made
DualSense: speaker: selector 6 (phone, calls, radio) on the pad's speaker and the television, as on the PS5
```

If the `DualSense:` lines are missing, the patch is not in the `larp.exe` you
are running: redo steps 3 and 4.

---

## Bringing over PS5 saves

1. **Decrypt** your PS5 GTA VI save, for example with Garlic Saves on a jailbroken
   PS5. You need the decrypted folder, such as `sdimg_SAVEDATASARC0002`, which
   contains `chives.dat` and a `SARCxxxx` file.
2. **Open `VI Save Transfer.exe`** and set the folders under **Options**: the CNF
   save folder (choosing the CNF folder itself works; it finds the slots), the
   folder with your decrypted PS5 saves, and the output folders. PS5 to LARP
   writes into the CNF save folder by default.

   The CNF save folder appears after the game has saved once in LARP.
3. **Go to PS5 to LARP**, tick the saves you want and press **Convert**. Each gets
   a free slot; existing slots are never overwritten.
4. **Launch the game** and go to Pause > Load Game. The PS5 save is listed there.

To go the other way, use **LARP to PS5**: it writes decrypted PS5 save folders
for GarlicTransfer to encrypt and upload. Slots the game itself has saved can't
be converted yet (the app shows them greyed out). See the app's README.txt for
details. A save from a different game
update than your Xbox build will say "Couldn't load".

---

## Optional settings

Add any of these to `launch.ps1` the same way as in step 5:

| Line | What it does |
|---|---|
| `$env:LARP_DUALSENSE = "0"` | Turns the PS5 DualSense behaviour off; the controller then works like any other pad |
| `$env:LARP_PROMPTS = "keys"` | Keyboard key caps instead of PlayStation icons (remove the line for Xbox icons) |
| `$env:LARP_DS_LOG = "1"` | Writes what is sent to the controller into play.log four times a second (for bug reports) |
| `$env:LARP_DS_RECORD = "1"` | Records the first six minutes of haptics to `dualsense_haptics.wav` in the CNF folder (for bug reports) |
| `$env:LARP_DS_SPEED_LIMITER = "0"` | Turns off the Adaptive Speed Limiter and the R2 notch, like switching Adaptive Speed Limiter off in the PS5's controller settings |
| `$env:LARP_DS_SPEAKER = "0"` | Turns off only the controller speaker: phone, call and radio sounds still play on your TV or speakers, as on a PS5 whose controller has no speaker |

---

## Troubleshooting

- **The build fails:** copy the first red `error:` line. It is almost always a
  missing tool from step 1.
- **"prompts … unknown build, cannot place hook":** your game exe is a different
  version from the one this was made for (`b99f876b…`).
- **No haptics, but triggers and rumble work:** check step 6, and that the
  controller is plugged in by USB.
- **No phone or radio sound from the controller:** the speaker needs the same
  USB audio as the haptics (step 6). Without it those sounds play on your TV or
  speakers, as on a PS5 whose controller has no speaker.
- **The light bar is blue at launch, and Create opens the map:** the patch is not
  in the build; see the log check in step 7.

---

## For developers: what changed in the CNF source

The files in `source-files\` replace or add to the CNF source:

| Area | Files |
|---|---|
| PS5 saves (`LARP_PATCH`) and the launch hooks | `apps/larp/src/run.rs` |
| PlayStation icons | `crates/larp-core/src/{lib,pad}.rs`, `crates/larp-formats/src/{lib,gfx}.rs`, `crates/larp-game/Cargo.toml`, `crates/larp-game/src/{lib,prompts}.rs`, `crates/larp-game/src/prompts/{font,hook,playstation}.rs`, `crates/larp-game/src/prompts/ps5-input-icons.gfx`, `crates/larp-loader/src/{lib,windows}.rs` |
| DualSense (new module) | `crates/larp-hle/src/modules/gameinput/dualsense/` (mod, haptics, speaker, trigger, notch, limiter, rumble, vehicle, watch) |
| Hooking helpers | `crates/larp-loader/src/detour.rs` (`jump_site`, for the speaker's routing) |
| PS5 controller picture | `crates/larp-gpu/src/texture.rs`, `crates/larp-gpu/src/ps5-controller.bc7.zlib` |
| DualSense hookup | `crates/larp-hle/Cargo.toml`, `crates/larp-hle/src/modules/{gameinput,d3d12x,kernel,lifecycle}.rs`, `crates/larp-hle/src/modules/gameinput/sdl.rs` |
| Lock file | `Cargo.lock` (adds `windows` to larp-hle's dependencies) |

The DualSense module has offline tests, including all 26 trigger effects
captured from a PS5. Its doc comments name the game addresses it hooks.
