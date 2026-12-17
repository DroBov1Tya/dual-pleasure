# Dual Pleasure

**Full PlayStation and Xbox controller support for your computer**: adaptive triggers, haptics,
lights, rumble and controller emulation, in a native Rust + Tauri desktop app.

[![CI](https://github.com/DroBov1Tya/dual-pleasure/actions/workflows/ci.yml/badge.svg)](https://github.com/DroBov1Tya/dual-pleasure/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/DroBov1Tya/dual-pleasure?include_prereleases&sort=semver)](https://github.com/DroBov1Tya/dual-pleasure/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## Features

- **Controllers:** DualSense, DualSense Edge, DualShock 4 (USB and Bluetooth), and Xbox pads
  through XInput. **Any other gamepad**, even an unbranded one, is read through its HID
  descriptor: sticks are told from triggers by where they rest, and buttons follow the
  standard pad layout. Pads are found as they connect, and each keeps its own profile.
- **Details for every pad:** name, vendor and product ID, serial number, firmware, device path,
  connected time, report rate and virtual device port, with copy buttons.
- **Live controller view:**
  - a realistic drawing that lights up held buttons, moving sticks, trigger travel and touches;
  - gyro and accelerometer traces;
  - battery, report rate, and what the pad is receiving.
- **Adaptive triggers:** every DualSense mode (resistance, weapon, vibration, bow, galloping,
  machine gun, slopes, per-zone, raw), with presets. Triggers can also buzz with game rumble.
- **Rumble:** 0–200% of what the game asks, with the improved DualSense emulation on firmware
  2.24 and later.
- **Haptics from sound (Windows):** the low end of what the PC plays drives the DualSense
  actuators, over USB and Bluetooth.
- **Emulation (Windows):**

  | Mode | Games see | Use it for |
  |---|---|---|
  | Xbox 360 | A wired Xbox 360 pad | Almost every PC game |
  | DualShock 4 | A DS4 with gyro and touchpad | Games and Steam with PlayStation support |
  | Wired DualSense | A DualSense on a cable (USB/IP) | DualSense games over Bluetooth, with haptics and triggers |
  | Off | The real pad | DualSense games on a cable |

  Every virtual pad is a real USB device to Windows, served by the app's own USB/IP server and
  attached by usbip-win2. No ViGEmBus is needed. While a virtual pad is active, the real pad is
  hidden from games, so input is never doubled.

- **Lights:**
  - light bar colour, brightness and effects (steady, breathing, rainbow, battery level);
  - player LEDs: player number, battery level, custom pattern or off;
  - mute LED behaviour.
- **Mod API:** UDP on `127.0.0.1:6969`. Mods written for DualSenseX work too.
- **Dark and light themes,** with colours checked against WCAG 2.1 AA.

| | Windows | macOS | Linux |
|---|:---:|:---:|:---:|
| Input, lights, triggers, rumble, mod API | ✓ | ✓ | ✓ |
| Emulation, haptics from sound, HidHide, XInput | ✓ | – | – |

## Install

Download from [Releases](https://github.com/DroBov1Tya/dual-pleasure/releases):

- **Windows x64:** NSIS installer or MSI.
- **Windows ARM64:** NSIS installer.
- **macOS Apple Silicon:** DMG.

Linux and macOS Intel build from source.

The builds are not code-signed yet:

- **Windows:** SmartScreen may warn. Choose *More info → Run anyway*.
- **macOS:** right-click the app → *Open*, or run:

  ```bash
  xattr -dr com.apple.quarantine "/Applications/Dual Pleasure.app"
  ```

**Windows drivers for emulation:**

- [usbip-win2](https://github.com/vadimgrn/usbip-win2/releases) attaches the virtual pads.
- [HidHide](https://github.com/nefarius/HidHide/releases) hides the real pad from games while a
  virtual pad stands in, so input is not doubled. Run the app as administrator to use it.

**Linux** needs hidraw access, for example with a udev rule:

```
KERNEL=="hidraw*", KERNELS=="*054C:*", MODE="0660", TAG+="uaccess"
```

## Quick start

1. Connect the pad by USB, or pair it over Bluetooth. For a DualSense, hold *PS + Create* until
   the light bar blinks.
2. Open Dual Pleasure. The pad appears in the sidebar.
3. Press buttons to check them, and click **Rumble** to test the motors.
4. On Windows, choose what games should see under **Emulation**.

Closing the window keeps the app in the tray, so controllers keep working.

**If something does not work:**

- **Double input or the camera turning on L2:** the game also sees the real pad. Install
  HidHide and run as administrator; the Emulation tab says what went wrong.
- **No haptics from sound:** play Windows audio on speakers or headphones, not on the
  controller.
- **Bluetooth stutter:** use a Bluetooth 5 adapter on a USB 2.0 port.

## Mod API

One JSON object per UDP datagram; every datagram gets a JSON reply. What a mod sets expires 60 s
after its last packet.

```json
{"controller": 0,
 "right_trigger": {"mode": "weapon", "start": 2, "end": 5, "strength": 8},
 "light": {"r": 255, "g": 0, "b": 0},
 "rumble": {"large": 200, "small": 0, "duration_ms": 300}}
```

| Field | Values |
|---|---|
| `controller` | An index, a MAC address, or omitted for all pads |
| `left_trigger`, `right_trigger` | A `mode` (`off`, `feedback`, `weapon`, `vibration`, `bow`, `galloping`, `machine`, `slope`, `multi_feedback`, `multi_vibration`, `raw`) with its fields |
| `light` | The light bar colour |
| `player_leds` | A 5-bit LED mask |
| `mic_led` | `off`, `on`, `pulse` or `toggle` |
| `rumble` | Strength and duration |
| `reset` | Clears earlier commands |

DSX packets (`{"instructions": [...]}`) are also accepted. Supported instruction types: status,
trigger update (modes 0–26), RGB, mic LED, player LED, reset and rumble.

## Build from source

You need:

- Rust 1.88 or later and Node.js 20 or later;
- on Linux, these packages: `libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
  libudev-dev libasound2-dev`.

```bash
cd projects/clients/desktop
npm install
npm run tauri dev      # run
npm run tauri build    # installers for this platform
npm run dev            # the UI in a browser with a demo pad (?kind=xbox / dual_shock4)
cargo test -p dp-protocol -p dp-core
```

## Architecture

```text
projects/protocol        shared types: controller, input, feedback, settings
projects/core            the engine
  device/                HID drivers for DualSense and DualShock 4, a generic HID driver, XInput
  session/               one thread per pad: read, emulate, compute feedback, write
  emulation/             USB/IP server and virtual pads: Xbox 360, DualShock 4, wired DualSense
  haptics/               audio capture, filter and resampler, USB and Bluetooth (report 0x32) output
  remote/                the mod API, including DSX compatibility
projects/clients/desktop Tauri app: Rust commands, plus a TypeScript UI
```

Dependencies point one way: `desktop → core → protocol`. The UI draws and asks; the engine
decides.

## Development

- New work starts on a `feature/*` branch taken from `dev`.
- When a feature is done, it is merged back into `dev` with `--no-ff`, so `dev` keeps the history
  of every feature.
- `main` only receives squash merges of `dev`.
- Releases are cut by pushing a `v*` tag on `main`. GitHub Actions then builds Windows x64 and
  ARM64 and macOS Apple Silicon, and publishes the release.
- CI tests every push on Windows, macOS and Linux.

## Credits and license

Dual Pleasure stands on the work of these projects and people:

- [SAxense](https://github.com/egormanga/SAxense), for the Bluetooth haptics format;
- DualSenseX, for the mod protocol;
- [HidHide](https://github.com/nefarius/HidHide) by Nefarius; the virtual DualShock 4 report
  descriptor is the one published in [ViGEmBus](https://github.com/nefarius/ViGEmBus)
  (BSD-3-Clause);
- the Xbox 360 descriptors as documented by partsnotincluded.com, tattiebogle.net and
  [GP2040-CE](https://github.com/OpenStickCommunity/GP2040-CE);
- [usbip-win2](https://github.com/vadimgrn/usbip-win2);
- [ds5-untethered](https://github.com/Midzer00/ds5-untethered), which proved the
  wired-over-Bluetooth idea (no code is used);
- Nielk1's trigger research, Linux `hid-playstation`, SDL and DS4Windows.

This is an independent project, not affiliated with Sony or Microsoft. DualSense, DualShock and
PlayStation are trademarks of Sony Interactive Entertainment; Xbox is a trademark of Microsoft.

[MIT License](LICENSE).
