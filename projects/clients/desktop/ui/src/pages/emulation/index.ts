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
  if (status.usbip.state !== "ready") {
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
    if (c?.hiding_problem) {
      problem.append(note(`Games also see the real controller, so input is doubled (for example the camera turns when L2 is pressed). ${c.hiding_problem}.`, "warn"));
    }
  };
  showProblem();
  const stopProblem = store.subscribe(showProblem);

  const wiredNote = note(
    "The controller must be connected by Bluetooth. On a cable, games already see the DualSense: choose No emulation.",
  );
  wiredNote.hidden = settings.emulation !== "dual_sense";

  // Hiding is forced on while a virtual controller is active.
  const hiding = h("div");
  const drawHiding = () => {
    clear(hiding);
    const emulating = settings.emulation !== "off";
    const hidhide = status.hidhide.state === "ready";
    hiding.append(
      toggleRow(
        "Hide the real controller from games",
        emulating || settings.hide_from_games,
        (v) => edit(() => (settings.hide_from_games = v)),
        !hidhide
          ? `Needs HidHide (${driverText(status.hidhide)}): ${HIDHIDE_URL}`
          : emulating
            ? "Always on while a virtual controller is active, so games never see the controller twice. Needs the app to run as administrator."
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
          ...(isDualSense
            ? [
                {
                  value: "dual_sense" as const,
                  title: "Wired DualSense",
                  text: "For DualSense games over Bluetooth: the game sees a controller on a cable, so haptics and adaptive triggers work wirelessly.",
                },
              ]
            : []),
          { value: "off", title: "No emulation", text: "Games read the controller directly. For DualSense games on a cable." },
        ],
        (v) => {
          edit(() => (settings.emulation = v));
          wiredNote.hidden = v !== "dual_sense";
          drawHiding();
        },
      ),
      wiredNote,
      hiding,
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
  return stopProblem;
}
