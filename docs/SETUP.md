# DualSense PS5 Parity for LARP (CNF)

This package turns the CNF build of LARP into a PS5-style GTA VI. It plays the
Xbox build of the game, but with PS5 saves and the PS5's DualSense behaviour.

| Feature | What you get |
|---|---|
| **PS5 saves** | Your decrypted PS5 saves (for example, extracted with Garlic Saves) show up under Load Game |
| **DualSense icons** | PlayStation button prompts in game |
| **Adaptive triggers** | The PS5 build's own trigger effects, including the R2 throttle notch |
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
ps5-save-converter\     turns a decrypted PS5 save into a LARP save slot
```

---

## Setup (one time)

### Step 1: Install the build tools

1. **Visual Studio Build Tools.** Download "Build Tools for Visual Studio" from
   https://visualstudio.microsoft.com/downloads/ (under "Tools for Visual Studio").
   In the installer, tick **"Desktop development with C++"**, install, then reboot.
2. **Rust.** Download `rustup-init.exe` from https://rustup.rs, run it, and press
   Enter to accept the defaults. The source pins the Rust version it needs.
3. **Node.js** (only for the PS5 save converter). Get it from https://nodejs.org.

Open a new PowerShell and check that each of these prints a version:

```
rustc --version
cargo --version
node --version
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
  Windows may scale the haptics with that volume.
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
```

If the `DualSense:` lines are missing, the patch is not in the `larp.exe` you
are running: redo steps 3 and 4.

---

## Bringing over PS5 saves

1. **Decrypt** your PS5 GTA VI save, for example with Garlic Saves on a jailbroken
   PS5. You need the decrypted folder, such as `sdimg_SAVEDATASARC0002`, which
   contains `chives.dat` and a `SARCxxxx` file.
2. **Point the converter at your saves folder.** Open
   `ps5-save-converter\Convert-PS5Save.cmd` in Notepad and change the
   `LARP_SAVES=` line to your CNF folder:

   ```
   <CNF folder>\data\7952987A\saves\0009000000000001\00000000-0000-0000-0000-00007952987a
   ```

   This folder appears after the game has saved once in LARP.
3. **Drag the decrypted save folder onto `Convert-PS5Save.cmd`.** It adds the save
   as a new slot and never overwrites an existing one.
4. **Launch the game** and go to Pause > Load Game. The PS5 save is listed there.

See `ps5-save-converter\README.txt` for details. A save from a different game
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

---

## Troubleshooting

- **The build fails:** copy the first red `error:` line. It is almost always a
  missing tool from step 1.
- **"prompts … unknown build, cannot place hook":** your game exe is a different
  version from the one this was made for (`b99f876b…`).
- **No haptics, but triggers and rumble work:** check step 6, and that the
  controller is plugged in by USB.
- **The light bar is blue at launch, and Create opens the map:** the patch is not
  in the build; see the log check in step 7.

---

## For developers: what changed in the CNF source

The files in `source-files\` replace or add to the CNF source:

| Area | Files |
|---|---|
| PS5 saves (`LARP_PATCH`) and the launch hooks | `apps/larp/src/run.rs` |
| PlayStation icons | `crates/larp-core/src/{lib,pad}.rs`, `crates/larp-formats/src/{lib,gfx}.rs`, `crates/larp-game/Cargo.toml`, `crates/larp-game/src/{lib,prompts}.rs`, `crates/larp-game/src/prompts/{font,hook,playstation}.rs`, `crates/larp-loader/src/{lib,windows}.rs` |
| DualSense (new module) | `crates/larp-hle/src/modules/gameinput/dualsense/` (mod, haptics, trigger, notch, rumble, vehicle, watch) |
| DualSense hookup | `crates/larp-hle/Cargo.toml`, `crates/larp-hle/src/modules/{gameinput,d3d12x,kernel,lifecycle}.rs`, `crates/larp-hle/src/modules/gameinput/sdl.rs` |
| Lock file | `Cargo.lock` (adds `windows` to larp-hle's dependencies) |

The DualSense module has offline tests, including all 26 trigger effects
captured from a PS5. Its doc comments name the game addresses it hooks.
