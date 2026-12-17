// Emulation: which virtual pad games see, whether the real one is hidden from them, and
// how the sticks and touchpad map onto it.

import { engine } from "../../api/engine";
import { store } from "../../app/state";
import type { ControllerInfo, EmulationTarget, TouchpadClick } from "../../api/types";
import { driverText } from "../../ui/format";
import { choices, field, note, section, select, slider, toggleRow } from "../../ui/fields";

export async function renderEmulation(el: HTMLElement, info: ControllerInfo): Promise<void> {
  const [settings, status] = await Promise.all([store.loadSettings(info.id), engine.systemStatus()]);
  const edit = (f: () => void) => store.edit(info.id, f);
  const isDualSense = info.kind === "dual_sense" || info.kind === "dual_sense_edge";
  const wiredNote = note(
    `Needs the usbip-win2 driver (${driverText(status.usbip)}) and HidHide (${driverText(status.hidhide)}). The real controller is hidden from games automatically, so run the app as administrator. Connect the controller by Bluetooth. usbip-win2: https://github.com/vadimgrn/usbip-win2/releases`,
    status.usbip.state === "ready" && status.hidhide.state === "ready" ? "info" : "warn",
  );
  wiredNote.hidden = settings.emulation !== "dual_sense";

  if (status.vigem.state !== "ready") {
    el.append(
      note(
        status.vigem.state === "missing"
          ? "ViGEmBus is not installed, so no virtual controller can be created. Install it from https://github.com/nefarius/ViGEmBus/releases and restart the app."
          : `ViGEmBus is unavailable: ${status.vigem.state === "error" ? status.vigem.detail : "it needs Windows"}.`,
        "warn",
      ),
    );
  }

  el.append(
    section(
      "What games see",
      choices<EmulationTarget>(
        settings.emulation,
        [
          { value: "xbox360", title: "Xbox 360", text: "Works in almost every PC game. The game's rumble reaches the controller." },
          { value: "dual_shock4", title: "DualShock 4", text: "For games and Steam with PlayStation support: gyro, touchpad, and the game sets the light bar colour." },
          ...(isDualSense
            ? [
                {
                  value: "dual_sense" as const,
                  title: "Wired DualSense",
                  text: "For DualSense games over Bluetooth: the game sees a controller on a cable, so haptics and adaptive triggers work wirelessly.",
                },
              ]
            : []),
          { value: "off", title: "No emulation", text: "For DualSense games on a cable: the game drives haptics and triggers itself." },
        ],
        (v) => {
          edit(() => (settings.emulation = v));
          wiredNote.hidden = v !== "dual_sense";
        },
      ),
      wiredNote,
      toggleRow(
        "Hide the real controller from games",
        settings.hide_from_games,
        (v) => edit(() => (settings.hide_from_games = v)),
        status.hidhide.state === "ready"
          ? "Games see only the virtual controller, so input is not doubled. Needs the app to run as administrator."
          : "Needs HidHide: https://github.com/nefarius/HidHide/releases",
        status.hidhide.state !== "ready",
      ),
    ),
    section(
      "Sticks and touchpad",
      field("Left stick dead zone", slider({ value: settings.sticks.left_deadzone, min: 0, max: 50, unit: "%", onInput: (v) => edit(() => (settings.sticks.left_deadzone = v)) })),
      field("Right stick dead zone", slider({ value: settings.sticks.right_deadzone, min: 0, max: 50, unit: "%", onInput: (v) => edit(() => (settings.sticks.right_deadzone = v)) })),
      field(
        "Touchpad click on Xbox 360",
        select<TouchpadClick>(
          settings.touchpad_click,
          [
            ["back", "Back button"],
            ["guide", "Guide button"],
            ["none", "Nothing"],
          ],
          (v) => edit(() => (settings.touchpad_click = v)),
        ),
      ),
    ),
  );
}
