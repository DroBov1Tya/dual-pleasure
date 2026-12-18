<div align="center">
  <img src="projects/clients/desktop/icons/128x128.png" width="84" alt="">
  <h1>Dual Pleasure</h1>
  <p><strong>Tune the feel of your controller. See every input it sends.</strong></p>
  <p>Adaptive triggers, haptics and live input diagnostics in a Rust and Tauri desktop app.</p>
  <p>
    <a href="https://github.com/DroBov1Tya/dual-pleasure/releases">Releases</a> &nbsp;·&nbsp;
    <a href="#quick-start">Quick start</a> &nbsp;·&nbsp;
    <a href="#windows-emulation">Windows emulation</a> &nbsp;·&nbsp;
    <a href="#mod-api">Mod API</a> &nbsp;·&nbsp;
    <a href="#build-from-source">Build from source</a>
  </p>
  <a href="https://github.com/DroBov1Tya/dual-pleasure/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/DroBov1Tya/dual-pleasure/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-4263eb"></a>
</div>

<br>

[![DualSense input monitor showing stick positions, trigger travel, touch, motion and feedback](docs/screenshots/controller.png)](docs/screenshots/controller.png)

<p align="center"><sub>Actual app screens captured in browser demo mode with simulated controller data. Click any screenshot to enlarge.</sub></p>

## Find your controller

<table>
<tr>
  <td align="center" width="25%"><img src="projects/clients/desktop/ui/public/controllers/dualsense.png" width="176" alt=""><br><strong>DualSense</strong><br><sub>USB · Bluetooth</sub></td>
  <td align="center" width="25%"><img src="projects/clients/desktop/ui/public/controllers/edge.png" width="176" alt=""><br><strong>DualSense Edge</strong><br><sub>USB · Bluetooth</sub></td>
  <td align="center" width="25%"><img src="projects/clients/desktop/ui/public/controllers/ds4.png" width="176" alt=""><br><strong>DualShock 4</strong><br><sub>USB · Bluetooth</sub></td>
  <td align="center" width="25%"><img src="projects/clients/desktop/ui/public/controllers/xbox.png" width="176" alt=""><br><strong>Xbox</strong><br><sub>Windows · XInput</sub></td>
</tr>
</table>

Other USB and Bluetooth gamepads can work through generic HID. Connect with the sticks and triggers at rest so the app can tell the axes apart. Each controller keeps its own settings.

## Quick start

1. Open a build from [Releases](https://github.com/DroBov1Tya/dual-pleasure/releases) or [build from source](#build-from-source).
2. Connect over USB or pair over Bluetooth. Hold **PS + Create** on a DualSense until the light bar blinks to enter pairing mode.
3. Select the controller. Move both sticks, press the triggers and choose **Test rumble**. Open **Details** for firmware, device IDs and the connection path.
4. For supported DualSense speaker effects, select **Native USB**. Choose **No emulation** to keep app feedback with direct input. For XInput games on Windows, [set up Xbox 360 output](#windows-emulation) before launching the game.

| Platform | Controller input and feedback | Virtual controllers | Audio haptics |
| --- | :---: | :---: | :---: |
| Windows | ✓ | ✓ | ✓ |
| macOS | ✓ | — | — |
| Linux | ✓ | — | — |

<details>
<summary><strong>Installers and Linux device permissions</strong></summary>

The release workflow targets Windows x64 (NSIS and MSI), Windows ARM64 (NSIS) and Apple Silicon (DMG). Linux and Intel Mac users can build from source. Builds are unsigned.

On Linux, grant your user access to the controller's hidraw device. An example udev rule for Sony devices follows.

```udev
KERNEL=="hidraw*", KERNELS=="*054C:*", MODE="0660", TAG+="uaccess"
```

</details>

## Adjust the feel

| Adaptive triggers | Lighting |
| --- | --- |
| [![L2 with progressive resistance and R2 with a short break point](docs/screenshots/triggers.png)](docs/screenshots/triggers.png) | [![DualSense Edge light bar and player indicators in the light theme](docs/screenshots/lighting.png)](docs/screenshots/lighting.png) |
| Try a rising pedal on L2 and a short break point on R2. The ten bars follow the trigger from rest to full travel. | Preview the light bar, set a custom player LED pattern or let the colour follow the battery. |

**Vibration** scales game rumble from 0 to 200%. On DualSense, you can route the large and small motors to L2 and R2. On Windows, **Audio haptics** turns low frequencies from speakers or headphones into DualSense feedback over USB or Bluetooth.

### Impact Focus

A long engine drone can mask a short collision. On Windows, open **Vibration**, enable **Haptics from sound** and switch on **Impact Focus**. The Rust audio filter reduces sustained bass while preserving sudden hits and their left/right balance. Toggle it during play to compare.

[![Impact Focus with captured bass in grey and filtered output in blue](docs/screenshots/impact.png)](docs/screenshots/impact.png)

The graph compares the captured bass with the filtered signal before the strength slider. This works over USB and Bluetooth on DualSense and DualSense Edge. Native game haptics bypass the filter. Impact Focus starts off and requires no game-specific settings.

## Windows emulation

### Native USB speaker effects

Connect a DualSense or DualSense Edge by USB and select **Emulation → Native USB** before starting the game. Keep your speakers or headphones as the Windows default output and leave the controller audio device enabled. Enable controller speaker effects in the game if it has a switch.

[![Native USB mode in the Emulation tab](docs/screenshots/native-usb.png)](docs/screenshots/native-usb.png)

[Supported Windows games](https://www.playstation.com/en-us/support/playstation-gaming-on-pc/) decide which effects to send to the controller. Dual Pleasure stops capturing audio, removes its own HidHide rule for this pad and leaves feedback to the game. Your saved settings return when you switch back. This mode needs no virtual controller driver and cannot add speaker cues to an Xbox-only game.

### Virtual controllers

Install [usbip-win2](https://github.com/vadimgrn/usbip-win2/releases) to attach a virtual USB device and [HidHide](https://github.com/nefarius/HidHide/releases) to keep games from also reading the physical pad. Start Dual Pleasure with administrator rights for HidHide. No ViGEmBus installation is required.

| Choose | When to use it |
| --- | --- |
| **Xbox 360** | A Windows game expects XInput. Start here for Elden Ring with a USB DualSense. |
| **DualShock 4** | The game accepts PlayStation input, including gyro and touchpad. |
| **Wired DualSense** | You are using Bluetooth and the game expects a USB DualSense for haptics and adaptive triggers. |
| **Native USB** | A supported game controls the real DualSense speaker, triggers, lights and haptics. |
| **No emulation** | The game reads the physical pad directly while the app controls feedback. Leave manual hiding off. |

[![Emulation targets, physical controller hiding and stick dead zones](docs/screenshots/emulation.png)](docs/screenshots/emulation.png)

## When L2 moves the camera

With **Xbox 360** running, check **Controller → Physical device** for **Hidden**. Resolve any HidHide warning under **Emulation** and restart the game. Then open **Diagnostics**, leave the right stick alone and squeeze L2 slowly to the stop and back.

[![Diagnostics showing L2 and LT moving together while the virtual right stick stays at zero](docs/screenshots/diagnostics.png)](docs/screenshots/diagnostics.png)

| Reading | What to check |
| --- | --- |
| Physical X and Y near 127–128, both Xbox peaks at 0 | The app sent a centred right stick throughout the pull. Check whether the game also reads a physical controller or another remapper. |
| Physical axes move and Xbox peaks rise | Repeat with the stick untouched. Adjust the right dead zone only if the physical stick drifts. |
| Physical axes stay centred but Xbox peaks rise | Repeat and capture the readings, controller model and connection type in an [issue](https://github.com/DroBov1Tya/dual-pleasure/issues). |

Peaks include reports between screen refreshes. They stay visible until the next pull. Diagnostics reads the outgoing XUSB report before Windows and the game process it.

## Mod API

Send one JSON object per UDP datagram to `127.0.0.1:6969` when the mod API is enabled. Each datagram gets a JSON reply. What a mod sets expires 60 s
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

- Use stable Rust and Node.js 22.12 or later.
- On Linux install `libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
  libudev-dev libasound2-dev`.

```bash
cd projects/clients/desktop
npm ci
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

The desktop client calls the Rust engine through Tauri commands. The engine owns HID parsing, stick mapping, trigger encoding, diagnostics and the USB/IP server.

## Development

- New work starts on a `feature/*` branch taken from `dev`.
- When a feature is done, it is merged back into `dev` with `--no-ff`, so `dev` keeps the history
  of every feature.
- `main` only receives squash merges of `dev`.
- Releases are cut by pushing a `v*` tag on `main`. GitHub Actions then builds Windows x64 and
  ARM64 and macOS Apple Silicon, and publishes the release.
- CI tests pull requests and pushes to main on Windows, macOS and Linux.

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
