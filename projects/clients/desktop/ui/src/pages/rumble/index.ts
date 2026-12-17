// Rumble: how strongly the game's rumble is felt, and a way to try each motor.

import { engine } from "../../api/engine";
import { store } from "../../app/state";
import type { ControllerInfo } from "../../api/types";
import { h } from "../../ui/dom";
import { button, field, note, section, select, slider, toggleRow } from "../../ui/fields";
import { hapticsText } from "../../ui/format";

import { impactMonitor } from "./impact";

const AUTO = "";

export async function renderRumble(el: HTMLElement, info: ControllerInfo): Promise<void | (() => void)> {
  const test = { large: 200, small: 200, ms: 1000 };
  const tester = section(
    "Motor test",
    field("Large motor", slider({ value: test.large, min: 0, max: 255, onInput: (v) => (test.large = v) })),
    field("Small motor", slider({ value: test.small, min: 0, max: 255, onInput: (v) => (test.small = v) })),
    field("Duration", slider({ value: test.ms, min: 100, max: 5000, step: 100, format: (v) => `${(v / 1000).toFixed(1)} s`, onInput: (v) => (test.ms = v) })),
    h(
      "div",
      { class: "button-row" },
      button("Rumble now", () => engine.testRumble(info.id, test.large, test.small, test.ms).catch((err) => console.error(err)), "primary"),
    ),
  );

  if (info.kind === "xbox") {
    el.append(note("An Xbox controller gets rumble from games directly. Check here that its motors work."), h("div", { class: "one-column" }, tester));
    return;
  }

  const settings = await store.loadSettings(info.id);
  const r = settings.rumble;
  const edit = (f: () => void) => store.edit(info.id, f);
  const isDualSense = info.kind === "dual_sense" || info.kind === "dual_sense_edge";

  // Two columns: the game's rumble and the motor test on the left; on a DualSense, haptics
  // from sound on the right.
  const first = h("div", { class: "column" });
  const second = h("div", { class: "column" });
  el.append(h("div", { class: "two-columns" }, first, second));
  first.append(
    section(
      "Rumble in games",
      field(
        "Strength",
        slider({ value: r.intensity, min: 0, max: 200, step: 5, unit: "%", onInput: (v) => edit(() => (r.intensity = v)) }),
        "100% is what the game asks for. Higher is stronger, up to double.",
      ),
      isDualSense
        ? toggleRow(
            "Improved motor emulation",
            r.improved_emulation,
            (v) => edit(() => (r.improved_emulation = v)),
            "Makes DualSense rumble feel closer to classic motors. Needs firmware 2.24 or later; older firmware uses the standard mode.",
          )
        : null,
    ),
  );
  let stop: (() => void) | undefined;
  if (isDualSense) {
    const outputs = await engine.audioOutputs().catch(() => [] as string[]);
    if (!el.isConnected) return;
    const built = hapticsSection(info.id, outputs);
    second.append(built.el);
    stop = built.stop;
    first.append(tester);
  } else {
    second.append(tester);
  }
  return stop;
}

/** Haptics from sound: Windows' sound, low end only, into the DualSense's actuators. */
function hapticsSection(id: string, outputs: string[]): { el: HTMLElement; stop: () => void } {
  const settings = store.settings.get(id)!;
  const hp = settings.haptics;
  const edit = (f: () => void) => store.edit(id, f);

  const status = h("p", { class: "haptics-status" });
  const showStatus = () => {
    const c = store.controllers.find((x) => x.id === id);
    if (!c) return;
    status.textContent = hapticsText(c.haptics);
    status.dataset.state = c.haptics.state;
  };
  showStatus();
  const stop = store.subscribe(showStatus);

  const known = hp.device && !outputs.includes(hp.device) ? [...outputs, hp.device] : outputs;
  const device = select<string>(
    hp.device ?? AUTO,
    [[AUTO, "Automatic: the first DualSense"], ...known.map((n) => [n, n] as [string, string])],
    (v) => edit(() => (hp.device = v === AUTO ? null : v)),
  );

  const monitor = impactMonitor();
  const el = section(
    "Haptics from sound",
    toggleRow(
      "Turn on haptics from sound",
      hp.enabled,
      (v) => edit(() => (hp.enabled = v)),
      "Use bass from Windows speakers or headphones. Wired DualSense emulation uses the game's own haptics instead.",
    ),
    status,
    toggleRow(
      "Impact Focus",
      hp.impact_focus,
      (v) => edit(() => (hp.impact_focus = v)),
      "Soften sustained bass so sudden hits stand out. Switch it on and off while playing to compare.",
    ),
    monitor.el,
    field("Controller audio output", device, "Only used on a cable. Over Bluetooth the haptics go to the controller directly."),
    field("Strength", slider({ value: hp.gain, min: 0, max: 400, step: 10, unit: "%", onInput: (v) => edit(() => (hp.gain = v)) })),
    field(
      "Cutoff frequency",
      slider({ value: hp.cutoff_hz, min: 40, max: 400, step: 10, unit: " Hz", onInput: (v) => edit(() => (hp.cutoff_hz = v)) }),
      "Sound above this is left out. Lower keeps only deep thuds; higher adds footsteps and gunshots.",
    ),
  );
  return { el, stop: () => { stop(); monitor.stop(); } };
}
