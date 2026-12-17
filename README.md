# Dual Pleasure

**Full-featured PlayStation and Xbox controller support for your computer.** Adaptive triggers,
haptics, light bar, player LEDs, rumble and controller emulation, in a native desktop app
written in Rust and Tauri.

[![CI](https://github.com/DroBov1Tya/dual-pleasure/actions/workflows/ci.yml/badge.svg)](https://github.com/DroBov1Tya/dual-pleasure/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/DroBov1Tya/dual-pleasure?include_prereleases&sort=semver)](https://github.com/DroBov1Tya/dual-pleasure/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

---

## Contents

- [Why](#why)
- [Highlights](#highlights)
- [Supported controllers](#supported-controllers)
- [Platform support](#platform-support)
- [Download and install](#download-and-install)
- [Quick start](#quick-start)
- [The app, tab by tab](#the-app-tab-by-tab)
- [Emulation modes](#emulation-modes)
- [Haptics](#haptics)
- [Mod API](#mod-api)
- [Settings file](#settings-file)
- [Troubleshooting](#troubleshooting)
- [Building from source](#building-from-source)
- [Architecture](#architecture)
- [Protocol notes](#protocol-notes)
- [Releasing](#releasing)
- [Acknowledgements](#acknowledgements)
- [Disclaimer and license](#disclaimer-and-license)

## Why

The DualSense is the most capable gamepad you can plug into a PC: adaptive triggers, voice-coil
haptics, a light bar, a microphone and a touchpad. Most PC games never touch any of it. Games
that do support it natively usually work only over a cable. Existing tools are closed source,
paid, or unstable.

Dual Pleasure is open source and free. It aims to make every feature of the pad work in every
game, over USB and Bluetooth.

## Highlights

- **Every controller in one place.** DualSense, DualSense Edge, DualShock 4 and Xbox
  controllers are found automatically as they connect. Each pad keeps its own profile, keyed by
  its Bluetooth address, so settings follow the pad whether it is on a cable or wireless.
- **Live controller view.** A realistic drawing of your pad lights up every button you press.
  The sticks move, the triggers fill, touches appear on the touchpad, and gyro and accelerometer
  traces scroll by. Battery, link, report rate and the feedback the pad is receiving are shown
  alongside, so you can check that everything works.
- **Adaptive triggers.** Every trigger mode the DualSense has, plus ready-made presets.
  Optionally the triggers can buzz along with game rumble, in any game.
- **Rumble that feels right.** Game rumble is scaled to taste (0–200%). On firmware 2.24+ the
  DualSense uses its improved rumble emulation.
- **Haptics from sound.** The low end of what your PC plays (explosions, engines, impacts) is
  turned into DualSense haptics, over USB and Bluetooth.
- **Controller emulation (Windows).** The pad can appear to games as:
  - an **Xbox 360** controller, for almost every PC game;
  - a **DualShock 4**, which passes gyro and touchpad through;
  - a **wired DualSense**, so DualSense-native games get haptics and adaptive triggers over
    Bluetooth.
- **Lights.** Light bar colour, brightness and effects (steady, breathing, rainbow, battery
  level). Player LEDs by slot, battery or a custom pattern. Mute LED behaviour.
- **Mod API.** Game mods drive triggers, lights and rumble over UDP. Mods written for
  DualSenseX work too.
- **Dark and light themes,** with colours checked against WCAG 2.1 AA.

## Supported controllers

| Controller | USB | Bluetooth | Notes |
|---|:---:|:---:|---|
| DualSense | ✓ | ✓ | Everything, including adaptive triggers and haptics |
| DualSense Edge | ✓ | ✓ | Function buttons and back paddles are shown in the live view |
| DualShock 4 (v1, v2, USB adapter) | ✓ | ✓ | Rumble, light bar, gyro, touchpad |
| Xbox controllers | ✓ | ✓ | Read through XInput on Windows: input, battery, rumble test |

## Platform support

| Feature | Windows | macOS | Linux |
|---|:---:|:---:|:---:|
| Input, battery and live controller view | ✓ | ✓ | ✓ |
| Rumble, adaptive triggers, lights, mod API | ✓ | ✓ | ✓ |
| Haptics from sound (captures system audio) | ✓ | – | – |
| Xbox 360 / DualShock 4 emulation | ✓ | – | – |
| Wired DualSense mode (haptics and triggers over Bluetooth) | ✓ | – | – |
| Hide the real pad from games (HidHide) | ✓ | – | – |
| Xbox controllers (XInput) | ✓ | – | – |

Release builds are published for **Windows x64**, **Windows ARM64** and **macOS on Apple
Silicon**. Linux and macOS Intel build from source and are tested in CI.

## Download and install

Get the latest version from the [Releases page](https://github.com/DroBov1Tya/dual-pleasure/releases).

| Platform | File |
|---|---|
| Windows x64 | `Dual.Pleasure_<version>_x64-setup.exe` (installer) or `Dual.Pleasure_<version>_x64_en-US.msi` |
| Windows ARM64 | `Dual.Pleasure_<version>_arm64-setup.exe` |
| macOS (Apple Silicon) | `Dual.Pleasure_<version>_aarch64.dmg` |

The builds are **not code-signed** yet.

- **Windows:** SmartScreen may warn on first launch. Choose *More info → Run anyway*.
- **macOS:** Gatekeeper may say the app is damaged or from an unidentified developer. Open it
  once with right-click → *Open*, or clear the quarantine flag:

  ```bash
  xattr -dr com.apple.quarantine "/Applications/Dual Pleasure.app"
  ```

### Windows drivers

Install these from their official pages, depending on what you want:

| Driver | Needed for |
|---|---|
| [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases) | Xbox 360 and DualShock 4 emulation |
| [HidHide](https://github.com/nefarius/HidHide/releases) | Hiding the real pad from games, so input is not doubled. Required for the wired DualSense mode. Run the app as administrator to change what is hidden. |
| [usbip-win2](https://github.com/vadimgrn/usbip-win2/releases) | The wired DualSense mode |

WebView2 is already part of Windows 10 and 11.

### Linux permissions

The app talks to the pad through `hidraw`. Give your user access with a udev rule, for example
`/etc/udev/rules.d/70-dual-pleasure.rules`:

```
KERNEL=="hidraw*", ATTRS{idVendor}=="054c", MODE="0660", TAG+="uaccess"
KERNEL=="hidraw*", KERNELS=="*054C:*", MODE="0660", TAG+="uaccess"
```

Then reload the rules with `sudo udevadm control --reload && sudo udevadm trigger` and
reconnect the pad.

## Quick start

1. Install the app (and on Windows, the drivers you need).
2. Connect the controller by USB, or pair it over Bluetooth in your system settings. Hold
   *PS + Create* until the light bar blinks to pair a DualSense.
3. Open Dual Pleasure. The controller appears in the sidebar and its page opens.
4. Press buttons and watch them light up. Pull the triggers. Click **Rumble** to test the
   motors.
5. On Windows, open **Emulation** and choose what games should see.

Closing the window keeps the app running in the tray, so controllers keep working while you
play. Quit from the tray menu.

## The app, tab by tab

### Summary

The top of each controller page shows:

- the pad and its ID, with the battery level shown large;
- its link (USB or Bluetooth), its emulation state and its player slot;
- quick actions: **Rumble** (a short test of both motors), **Lighting**, **Triggers** and
  **Emulation**.

### Controller

Everything you need to check that a pad works:

- **Live drawing.** Held buttons glow in the pad's own light bar colour. The sticks move, the
  triggers fill, and touches show where your fingers are. The light bar, player LEDs and mute
  LED show what the pad is told.
- **Raw values.** Stick positions (0–255), trigger travel (0–255) and touch coordinates.
- **Status.** Connection, battery and charging, report rate in Hz, emulation, player slot,
  whether the pad is hidden from games, and haptics state.
- **What the controller receives.** Live meters for the large motor, the small motor and haptics
  from sound. Also shown: the rumble the game asked for, the light bar colour, the trigger
  effects and the mute LED.
- **Rumble test.** Run the left motor, the right motor, or both.
- **Motion.** Gyroscope and accelerometer traces for the last three seconds (PlayStation pads).

### Lighting

- **Light bar:**
  - colour picker and presets;
  - brightness;
  - effect: steady, breathing, rainbow (with speed), battery level (green to red, blinking
    below 15%), or off.
- **Let the game set the colour.** In DualShock 4 emulation, games can change the light bar
  themselves, as on a console.
- **Player lights (DualSense):** player number (the PS5 patterns), battery level, a custom
  five-light pattern, or off. Three brightness levels.
- **Mute light (DualSense):** toggled by the mute button, always on, always off, or blinking.

### Triggers (DualSense)

Each trigger has its own effect. The zone strip shows where along the trigger's travel it
pushes back.

| Effect | What it feels like | Parameters |
|---|---|---|
| Resistance | Constant resistance from a point onward | start, strength |
| Weapon trigger | A wall that gives way with a click | start, end, strength |
| Vibration | Buzzing from a point onward | position, amplitude, frequency |
| Bow | Tension that builds, then snaps back | start, end, strength, snap force |
| Galloping | Two beats per cycle, like hooves | start, end, first beat, second beat, frequency |
| Machine gun | Alternating pulses | start, end, amplitude A/B, frequency, period |
| Rising resistance | Resistance that ramps between two points | start, end, strength at start/end |
| Resistance per zone | A strength for each of the 10 zones | 10 strengths |
| Vibration per zone | An amplitude for each of the 10 zones | frequency, 10 amplitudes |
| Raw bytes | The 11 bytes the pad takes, for experiments | 11 bytes |

Presets: *Pistol, Stiff trigger, Assault rifle, Machine gun, Bow, Galloping, Gas pedal, Brake,
Soft*.

Two more options:

- **Triggers rumble with the game.** While the game rumbles, the left trigger buzzes with the
  large motor and the right trigger with the small one.
- **Let mods change the triggers and lights.** Allows the [mod API](#mod-api) to override them.

### Vibration

- **Rumble strength:** 0–200% of what the game asks.
- **Improved motor emulation (DualSense):** closer to classic rumble motors. It needs firmware
  2.24 or later and is ignored on older firmware.
- **Haptics from sound (DualSense):** see [Haptics](#haptics).
- **Motor test:** large and small motor strength, and duration.

### Emulation (Windows)

See [Emulation modes](#emulation-modes). Also on this tab:

- **Hide the real controller from games:** uses HidHide.
- **Stick dead zones:** radial, rescaled so the stick still reaches full travel.
- **Touchpad click on Xbox 360:** Back, Guide, or nothing.

### Settings

- **Appearance:** dark (the default), light, or match the system.
- **Window:** close to the tray, start minimized.
- **Game mods:** turn the mod API on or off, and set its UDP port.
- **Drivers:** the state of ViGEmBus, HidHide and usbip-win2, and where the settings file is.

## Emulation modes

| Mode | Games see | Best for |
|---|---|---|
| **Xbox 360** (default on Windows) | A wired Xbox 360 controller (ViGEmBus) | Almost every PC game. Game rumble reaches the pad. |
| **DualShock 4** | A DualShock 4 (ViGEmBus) | Games and Steam with PlayStation support. Gyro and touchpad pass through, and the game can set the light bar. |
| **Wired DualSense** | A DualSense on a USB cable (USB/IP, usbip-win2) | DualSense-native games while the pad is on **Bluetooth**. The game's adaptive triggers, lights and haptics reach the pad wirelessly. |
| **No emulation** | The real pad | DualSense-native games over a cable. |

When the pad is emulated, games may see two controllers: the real one and the virtual one. Turn
on **Hide the real controller from games** (HidHide) to avoid that. The wired DualSense mode
turns it on automatically.

### How the wired DualSense mode works

1. The app runs a local USB/IP server that presents a DualSense exactly as a real one appears
   on a cable. That includes its USB descriptors, its four-channel audio device (speaker and
   haptics), its microphone and its HID interface.
2. usbip-win2 attaches that device to Windows. Games see a wired DualSense.
3. Input from the Bluetooth pad is passed to the virtual pad in real time.
4. What the game sends to the virtual pad is carried to the real one over Bluetooth:
   - output reports (triggers, lights, rumble) become Bluetooth report `0x31`;
   - the haptic audio on speaker channels 3–4 (48 kHz) is filtered, brought down to 3 kHz and
     sent as Bluetooth report `0x32`.
5. Feature reports (calibration, firmware info) are read from the real pad on demand.

## Haptics

The DualSense's actuators are speakers you feel rather than hear.

- **Over USB,** the pad's audio output has four channels, and channels 3 and 4 drive the left
  and right actuators. Games made for the DualSense write haptics there themselves.
- **Over Bluetooth,** the same signal travels inside HID output report `0x32` as 3 kHz signed
  8-bit stereo PCM.

**Haptics from sound** brings this to any game on Windows. What the system plays is captured
(WASAPI loopback) and run through a 4th-order Butterworth low-pass (160 Hz by default,
adjustable from 40 to 400 Hz). It is then sent to the actuators:

- over USB, into channels 3–4 of the pad's audio output;
- over Bluetooth, as report `0x32`, paced every 10.67 ms.

Gain goes up to 400%, and latency stays under 40 ms. While the game is not rumbling, the rumble
flags are left out of the output report so they do not mute the actuators.

For haptics from sound, Windows must play its sound on speakers or headphones, not on the
controller itself.

## Mod API

The app listens on `127.0.0.1:6969` (UDP, configurable in Settings). Each datagram is one JSON
object, and each gets a JSON reply. What mods set lapses 60 seconds after their last packet.

### Native format

```json
{
  "controller": 0,
  "right_trigger": { "mode": "weapon", "start": 2, "end": 5, "strength": 8 },
  "left_trigger": { "mode": "feedback", "start": 3, "strength": 5 },
  "light": { "r": 255, "g": 0, "b": 0 },
  "player_leds": 21,
  "mic_led": "on",
  "rumble": { "large": 200, "small": 0, "duration_ms": 300 },
  "reset": false
}
```

| Field | Meaning |
|---|---|
| `controller` | Index in connection order, a MAC address string, or omitted for every pad |
| `left_trigger`, `right_trigger` | A trigger effect: `mode` is `off`, `feedback`, `weapon`, `vibration`, `bow`, `galloping`, `machine`, `slope`, `multi_feedback`, `multi_vibration` or `raw`, with that mode's fields as listed in [Triggers](#triggers-dualsense) |
| `light` | Light bar colour |
| `player_leds` | Bit mask of the five player LEDs (bit 0 = leftmost) |
| `mic_led` | `off`, `on`, `pulse` or `toggle` |
| `rumble` | Extra rumble for `duration_ms` (up to 10 s) |
| `reset` | Clear everything earlier packets set |

Reply: `{"ok": true, "controllers": ["e8:47:3a:..."]}`, or `{"ok": false, "error": "..."}`.

Try it from a shell:

```bash
echo '{"right_trigger":{"mode":"weapon","start":2,"end":5,"strength":8}}' | nc -u -w1 127.0.0.1 6969
```

### DualSenseX compatibility

Mods written for DualSenseX work unchanged. The app answers with a DSX-style status and device
list.

```json
{ "instructions": [ { "type": 1, "parameters": [0, 2, 22, 2, 5, 8] } ] }
```

| Type | Instruction | Supported |
|---|---|---|
| 0 | GetDSXStatus | ✓ |
| 1 | TriggerUpdate (all modes 0–26, except CustomTriggerValue) | ✓ |
| 2 | RGBUpdate (with optional brightness) | ✓ |
| 5 | MicLED | ✓ |
| 6 | PlayerLEDNewRevision | ✓ |
| 7 | ResetToUserSettings | ✓ |
| 9 | Rumble | ✓ |
| 3, 4, 8, 10, 11 | PlayerLED (old), TriggerThreshold, ToMode, Haptics, Audio | Reported as unsupported |

## Settings file

Settings are saved as JSON every time they change:

| OS | Path |
|---|---|
| Windows | `%APPDATA%\DualPleasure\settings.json` |
| macOS | `~/Library/Application Support/DualPleasure/settings.json` |
| Linux | `~/.config/DualPleasure/settings.json` |

If the file is broken, it is set aside as `settings.json.broken` and defaults are used. The
theme choice is kept by the window itself.

## Troubleshooting

| Problem | What to do |
|---|---|
| The pad does not appear | Check that the system sees it (Bluetooth settings, or another USB cable/port). On Linux, add the udev rule. A pad paired over Bluetooth but switched off is skipped on purpose. |
| Games see two controllers | Turn on *Hide the real controller from games* (needs HidHide and running as administrator). |
| "ViGEmBus is not installed" | Install ViGEmBus and restart the app. |
| Wired DualSense stays "connecting" or fails | Install usbip-win2 and HidHide, run as administrator, and make sure the pad is on Bluetooth (on a cable it is not needed). |
| No haptics from sound | Make Windows play sound on speakers or headphones, not on the controller. Over USB, check the *Controller audio output* choice. |
| Weak rumble | Raise *Rumble strength*. On older firmware, turn off *Improved motor emulation*. |
| Bluetooth stutters | Use a Bluetooth 5 adapter on a USB 2.0 port or a short extension, away from USB 3.0 devices and 2.4 GHz dongles. |

Logs are printed to the console with `RUST_LOG=info` (or `debug` for more).

## Building from source

### Requirements

- Rust (stable, 1.88 or later), from [rustup](https://rustup.rs)
- Node.js 20 or later
- Platform libraries:
  - **Windows:** Visual Studio Build Tools (C++), WebView2.
  - **macOS:** Xcode Command Line Tools.
  - **Linux:**

    ```bash
    sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libudev-dev libasound2-dev
    ```

### Run and build

```bash
cd projects/clients/desktop
npm install
npm run tauri dev       # run with live reload
npm run tauri build     # installers for this platform
```

`npm run dev` opens the window in a browser with a demo controller, so you can work on the
interface without hardware. Add `?kind=dual_shock4` or `?kind=xbox` to the URL to see other
models.

### Tests

```bash
cargo test -p dp-protocol -p dp-core
cd projects/clients/desktop && npm run typecheck
```

The engine tests cover:

- report parsing and building for every model, Bluetooth CRCs and trigger encodings;
- emulation mapping, light effects, the audio filters and resampler;
- the mod API and DSX compatibility;
- the USB/IP protocol, and the virtual DualSense end to end over TCP.

### Cross-compiling for Windows from macOS or Linux

```bash
brew install mingw-w64            # or your distribution's mingw-w64 package
rustup target add x86_64-pc-windows-gnu
cd projects/clients/desktop
npx tauri build --target x86_64-pc-windows-gnu --no-bundle
```

Ship `WebView2Loader.dll` from `target/x86_64-pc-windows-gnu/release/` next to the `.exe`.

## Architecture

The code is one engine and a thin window over one shared vocabulary:

```text
projects/
  protocol/          the vocabulary: controller, input, feedback, settings, system (no logic)
  core/              the engine
    app/             Engine: discovery, roster of connected pads, Xbox pads, shared state
    device/          HID: catalog, Bluetooth link and CRC, dualsense/, dualshock4/, xinput/
    session/         one thread per pad: runner, emulation, commands, feedback/ (lights, LEDs, triggers)
    emulation/       virtual pads:
      bus/           our own ViGEmBus client (Xbox 360, DualShock 4 with notifications)
      mapping/       input to Xbox 360 and DS4 reports, dead zones
      usbip/         USB/IP server, virtual wired DualSense, usbip-win2 attach
    haptics/         haptics from sound: dsp/ (filter, resampler), stream/ (capture, USB, Bluetooth)
    remote/          the mod API: native packets and DSX compatibility
    platform/        HidHide
    settings/        the settings file
  clients/desktop/   Tauri app: src/ (commands, tray, window) and ui/ (TypeScript, by domain)
```

Dependencies point one way: `desktop → core → protocol`. The window only draws and asks. Every
decision is made in the engine.

**Data flow for one pad:**

1. The pad's thread reads an input report (USB or Bluetooth) and parses it into the common
   input shape.
2. It feeds the virtual pad (ViGEmBus or USB/IP), if any.
3. It works out the feedback from every source: the settings, the game's rumble and light bar,
   mods, tests, the battery and the clock. This becomes one output report, written only when
   something changed.
4. It publishes telemetry (input and feedback, at about 60 Hz) and state (battery, emulation,
   haptics) to the window.

## Protocol notes

Notes for anyone working on the low-level parts:

- **DualSense output:** a 47-byte common block, after `0x02` on USB or `0x31 seq 0x10` on
  Bluetooth. The Bluetooth version has a CRC-32 at bytes 74–77, computed over `0xA2` followed
  by the report.
  - Flags: valid flag 0 (rumble, haptics select, trigger effects), valid flag 1 (mic LED, power
    save, light bar, player LEDs), valid flag 2 at byte 38 (LED brightness, light bar setup,
    improved rumble).
  - Positions: right trigger at 10, left trigger at 21, RGB at 44–46.
- **DualSense input:** USB `0x01`, or Bluetooth `0x31` shifted by one byte.
  - Battery is in byte 52 of the payload: low nibble is the level, high nibble the charge state.
  - Reading feature report `0x05` or `0x09` switches a Bluetooth pad to full reports. `0x09`
    holds the MAC address, `0x20` the firmware versions.
- **Bluetooth haptics:** report `0x32`, 141 bytes:
  - `91 07 FE 00 00 00 00 FF <counter>` is a control sub-packet;
  - `92 40` is followed by 64 bytes of signed 8-bit stereo PCM at 3 kHz;
  - CRC as above, one report every 10.67 ms.
- **Adaptive trigger encodings:** modes `0x21` feedback, `0x22` bow, `0x23` galloping, `0x25`
  weapon, `0x26` vibration, `0x27` machine and `0x05` off. Zones are 10-bit masks, and forces
  are packed 3 bits per zone.
- **USB/IP:** protocol 1.1.1. Only `OP_REQ_IMPORT` is needed by usbip-win2. Non-isochronous
  replies carry `number_of_packets = -1`. Isochronous audio is completed on a 1 ms frame clock.

## Releasing

Push a version tag. GitHub Actions builds every release target, attaches the installers to a
GitHub release and publishes it once all builds succeed:

```bash
git tag v0.2.0
git push origin v0.2.0
```

| Target | Runner | Bundles |
|---|---|---|
| Windows x64 | windows-latest | NSIS, MSI |
| Windows ARM64 | windows-latest (cross-compiled) | NSIS |
| macOS Apple Silicon | macos-latest | DMG, app archive |

The version in the app comes from the tag. Every push to `main` and every pull request runs the
engine tests on Windows, macOS and Linux (`.github/workflows/ci.yml`).

## Acknowledgements

This project stands on the shoulders of the people who reverse-engineered these controllers and
built the drivers it relies on:

- [**SAxense**](https://github.com/egormanga/SAxense) by egormanga, for the Bluetooth haptics
  report format.
- **DualSenseX** by Paliverse, for the mod protocol this app is compatible with.
- [**ViGEmBus**](https://github.com/nefarius/ViGEmBus) and
  [**HidHide**](https://github.com/nefarius/HidHide) by Nefarius. Our ViGEmBus client follows
  the MIT-licensed [vigem-client](https://crates.io/crates/vigem-client) crate.
- [**usbip-win2**](https://github.com/vadimgrn/usbip-win2) by vadimgrn.
- [**ds5-untethered**](https://github.com/Midzer00/ds5-untethered) by Midzer00, for proving the
  wired-DualSense-over-Bluetooth idea and documenting the real pad's descriptors. No code from
  it is used here.
- **Nielk1's** trigger effect research, the Linux `hid-playstation` driver, SDL and
  DS4Windows, for documenting the report layouts.

## Disclaimer and license

Dual Pleasure is an independent project. It is not affiliated with or endorsed by Sony
Interactive Entertainment or Microsoft. *DualSense*, *DualShock* and *PlayStation* are trademarks
of Sony Interactive Entertainment. *Xbox* is a trademark of Microsoft.

Released under the [MIT License](LICENSE).
