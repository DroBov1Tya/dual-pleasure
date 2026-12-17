# Dual Pleasure

DualSense, DualSense Edge, DualShock 4 and Xbox controllers, with full feedback:
rumble, adaptive triggers, the light bar, player LEDs and the mic LED. Rust and Tauri 2.

## What it does

- **Finds controllers** over USB and Bluetooth as they connect. Each pad keeps its profile by
  its MAC address, whichever link it uses.
- **Mirrors a pad as a virtual Xbox 360 or DualShock 4** through ViGEmBus. A game's rumble
  reaches the DualSense or DS4. In DS4 mode the gyro and touchpad pass through, and the game
  can set the light bar colour.
- **Virtual wired DualSense** (DualSense on Bluetooth). The app serves a wired DualSense
  over USB/IP and attaches it to Windows with usbip-win2:
  - games made for the DualSense see a pad on a cable;
  - what they send it reaches the real pad over Bluetooth: adaptive triggers and lights as
    report 0x31, and the haptic audio from speaker channels 3–4 (48 kHz, brought down to
    3 kHz) as report 0x32;
  - the real pad is hidden from games with HidHide automatically.

  It emulates the real pad's descriptors: 4-channel audio, microphone (silence) and HID.
  Feature report reads go to the real pad.
- **DualSense rumble** uses the classic two-motor emulation. The improved emulation turns on
  automatically on firmware 2.24 and later, and is always on for the Edge.
- **Haptics from sound (DualSense, USB and Bluetooth)**: what Windows plays is captured
  through WASAPI loopback and run through a 4th-order Butterworth low-pass (160 Hz by
  default, adjustable). Over USB it goes to channels 3 and 4 of the pad's audio output, where
  its actuators listen. Over Bluetooth it goes as output report 0x32: 3 kHz signed 8-bit
  stereo PCM, 32 frames per report every 10.67 ms, the format found by
  [SAxense](https://github.com/egormanga/SAxense). Gain,
  cutoff and the audio output are settings. Latency stays under 40 ms. While the game is not
  rumbling, the rumble flags are left out of the output report so they do not mute the
  actuators. The Controller tab shows the haptics level live.
- **Adaptive triggers**:
  - all modes: resistance, weapon trigger, vibration, bow, galloping, machine gun, slope,
    per-zone, raw bytes;
  - ready-made presets;
  - triggers that buzz along with the game's rumble.
- **Light bar**:
  - colour, brightness;
  - effects: steady, breathing, rainbow, by battery level;
  - player LEDs: by slot, by battery or a custom pattern, with three brightness levels;
  - mute LED: toggled by the button, on, off or blinking.
- **Controller tab**:
  - a live diagram of the pad with pressed buttons, sticks, triggers and touches;
  - connection, battery, report rate, emulation and player slot;
  - gyro and accelerometer graphs;
  - what the pad is receiving, plus motor test buttons.
- **Xbox controllers** show up through XInput, with input, battery and a rumble test.
- **HidHide** hides the physical pad from games so they see only the virtual one, with no
  double input.
- **Mod API** on UDP `127.0.0.1:6969`: our own JSON packets, plus **DualSenseX mod packets**
  (`instructions[]`). Mod commands expire after 60 seconds without a new packet.

## Platforms

| | Windows | macOS | Linux |
|---|---|---|---|
| Input, battery, live controller view | ✓ | ✓ | ✓ |
| Rumble, adaptive triggers, lights, mod API | ✓ | ✓ | ✓ |
| Bluetooth haptics from the wired DualSense mode | ✓ | | |
| Haptics from sound (captures system audio) | ✓ | | |
| Xbox 360 / DualShock 4 emulation, HidHide, wired DualSense | ✓ | | |
| Xbox controllers (XInput) | ✓ | | |

Linux needs read and write access to the pad's hidraw device (a udev rule for VID 054C).

## What you need on Windows

- [ViGEmBus](https://github.com/nefarius/ViGEmBus/releases) for emulation.
- [usbip-win2](https://github.com/vadimgrn/usbip-win2/releases) for the virtual wired
  DualSense.
- [HidHide](https://github.com/nefarius/HidHide/releases), optional (required for the
  virtual wired DualSense). Hiding a pad needs the
  app to run as administrator.
- WebView2. It ships with Windows 10 and 11.
- For haptics from sound: the Windows default output set to speakers or headphones, not the
  controller.
- Bluetooth: a pad that is paired but switched off is skipped, and a pad that sends nothing
  for 3 seconds counts as disconnected.

## Build

```bash
cd projects/clients/desktop
npm install
npm run tauri dev      # development
npm run tauri build    # NSIS and MSI installers
```

UI without hardware: `npm run dev` opens the window in a browser with a demo controller.

Engine tests (they run on any OS):

```bash
cargo test -p dp-protocol -p dp-core
```

## Releases

Pushing a version tag builds every platform on GitHub Actions and attaches the installers to
a draft release:

```bash
git tag v0.2.0
git push origin v0.2.0
```

Windows gets NSIS and MSI, macOS gets DMG (Apple Silicon and Intel), Linux gets AppImage,
deb and rpm. The version comes from the tag. Every push to `main` and every pull request runs
the engine tests on all three platforms (`.github/workflows/ci.yml`).

## Structure

Same rules as duskcode: domains, not layers. A module is a folder with a `mod.rs` front door.
A file that grows a second job becomes a folder.

```text
projects/
  protocol/        shared vocabulary: controller, input, feedback, settings, system
  core/            the engine
    device/        HID devices: catalog, link (BT CRC), dualsense/, dualshock4/, xinput/
    emulation/     virtual pads: bus/ (our own ViGEmBus client), mapping/, pad, slot,
                   usbip/ (USB/IP server, virtual wired DualSense, usbip-win2 attach)
    session/       one controller's thread: runner, command, feedback/ (light, leds, triggers)
    haptics/       haptics from sound: stream (loopback to DualSense), dsp/ (filter, resample)
    remote/        mod API: our packet format and DSX compatibility
    platform/      HidHide
    settings/      settings file
    app/           Engine: discovery, roster, xbox
  clients/desktop/ Tauri: src/ (commands/, shell/) and ui/ (TypeScript, by domain)
```

## Mod API

```json
{"controller": 0,
 "right_trigger": {"mode": "weapon", "start": 2, "end": 5, "strength": 8},
 "light": {"r": 255, "g": 0, "b": 0},
 "rumble": {"large": 200, "small": 0, "duration_ms": 300}}
```

`controller` is an index, a MAC address, or omitted for every pad. `"reset": true` clears
earlier commands. A DSX packet such as `{"instructions":[{"type":1,"parameters":[0,2,22,2,5,8]}]}`
also works and gets a DSX-style reply.

## Not done yet

- Sound to the pad's own speaker and headphone jack.
- Gyro as mouse or stick, touchpad as mouse, per-game profiles, button remapping, macros.
