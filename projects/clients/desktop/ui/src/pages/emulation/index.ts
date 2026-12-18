// Emulation: which virtual pad games see, whether the real one is hidden from them, and
// how the sticks and touchpad map onto it.

import { engine } from "../../api/engine";
import { store } from "../../app/state";
import type { ControllerInfo, EmulationTarget, TouchpadClick } from "../../api/types";
import { clear, h } from "../../ui/dom";
import { driverText } from "../../ui/format";
import { choices, field, note, section, select, slider, toggleRow } from "../../ui/fields";

const USBIP_URL = "https://github.com/vadimgrn/usbip-win2/releases";
const HIDHIDE_URL = "https://github.com/nefarius/HidHide/releases";

export async function renderEmulation(el: HTMLElement, info: ControllerInfo): Promise<() => void> {
  const [settings, status] = await Promise.all([store.loadSettings(info.id), engine.systemStatus()]);
  const edit = (f: () => void) => store.edit(info.id, f);
  const isDualSense = info.kind === "dual_sense" || info.kind === "dual_sense_edge";

  // The virtual controllers are USB devices our own code serves; usbip-win2 attaches them.
  if (status.usbip.state !== "ready" && settings.emulation !== "native_usb") {
    el.append(
      note(
        status.usbip.state === "unsupported"
          ? "Virtual controllers are available on Windows only."
          : `Virtual controllers need the usbip-win2 driver (${driverText(status.usbip)}). Install it from ${USBIP_URL} and restart the app.`,
        "warn",
      ),
    );
  }

  // Why games might still see the real controller, live.
  const problem = h("div");
  const showProblem = () => {
    clear(problem);
    const c = store.controllers.find((x) => x.id === info.id);
    if (c?.emulation.state === "failed") problem.append(note(c.emulation.detail, "warn"));
    if (c?.hiding_problem) {
      problem.append(note(settings.emulation === "native_usb" ? c.hiding_problem : `${c.hiding_problem}. Check device hiding before launching the game. A second input can make L2 move the camera.`, "warn"));
    }
  };
  showProblem();

  const wiredNote = note(
    "The controller must be connected by Bluetooth. On a cable, games already see the DualSense: choose No emulation.",
  );
  wiredNote.hidden = info.transport === "bluetooth" || settings.emulation !== "dual_sense";

  // Hiding is forced on while a virtual controller is active.
  const hiding = h("div");
  const drawHiding = () => {
    clear(hiding);
    if (settings.emulation === "native_usb") {
      hiding.append(note("Start the game after selecting this mode. Keep headphones or speakers as your Windows default and leave the DualSense audio device enabled. Turn on controller speaker effects in the game if available. App feedback pauses until you switch modes."));
      return;
    }
    const emulating = settings.emulation !== "off";
    const hidhide = status.hidhide.state === "ready";
    hiding.append(
      toggleRow(
        "Hide the real controller from games",
        emulating ? (store.controllers.find((c) => c.id === info.id)?.hidden ?? false) : settings.hide_from_games,
        (v) => edit(() => (settings.hide_from_games = v)),
        !hidhide
          ? `Needs HidHide (${driverText(status.hidhide)}): ${HIDHIDE_URL}`
          : emulating
            ? "HidHide status for this device. Start Dual Pleasure before launching the game."
            : "Games will not see this controller. Needs the app to run as administrator.",
        !hidhide || emulating,
      ),
    );
  };
  drawHiding();

  el.append(
    problem,
    section(
      "What games see",
      choices<EmulationTarget>(
        settings.emulation,
        [
          { value: "xbox360", title: "Xbox 360", text: "Works in almost every PC game. The game's rumble reaches the controller." },
          { value: "dual_shock4", title: "DualShock 4", text: "For games and Steam with PlayStation support: gyro, touchpad, and the game sets the light bar colour." },
          ...(isDualSense && (info.transport === "bluetooth" || settings.emulation === "dual_sense")
            ? [
                {
                  value: "dual_sense" as const,
                  title: "Wired DualSense",
                  text: "For DualSense games over Bluetooth: the game sees a controller on a cable, so haptics and adaptive triggers work wirelessly.",
                },
              ]
            : []),
          ...(isDualSense && ((info.transport === "usb" && status.usbip.state !== "unsupported") || settings.emulation === "native_usb")
            ? [{ value: "native_usb" as const, title: "Native USB", text: "Let supported PC games send selected sounds to the DualSense speaker and control haptics directly." }]
            : []),
          { value: "off", title: "No emulation", text: "Games read the controller directly. Dual Pleasure keeps control of feedback." },
        ],
        (v) => {
          edit(() => (settings.emulation = v));
          wiredNote.hidden = info.transport === "bluetooth" || v !== "dual_sense";
          drawHiding();
        },
      ),
      wiredNote,
      hiding,
    ),
    ...(settings.emulation === "native_usb" ? [] : [section(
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
    )]),
  );
  return store.subscribe(() => { showProblem(); drawHiding(); });
}
