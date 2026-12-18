// One trigger's editor: a mode, the mode's parameters, and a strip of the ten zones of the
// trigger's travel showing where it pushes back.

import type { TriggerEffect, TriggerMode } from "../../api/types";
import { clear, h } from "../../ui/dom";
import { field, select, slider } from "../../ui/fields";
import { triggerModeName } from "../../ui/format";
import { engine } from "../../api/engine";
import { defaultFor, PARAMS, PRESETS } from "./presets";

const MODES = Object.keys(triggerModeName) as TriggerMode[];

export function triggerEditor(title: string, initial: TriggerEffect, onChange: (e: TriggerEffect) => void): HTMLElement {
  let effect: TriggerEffect = structuredClone(initial);
  const strip = h("div", { class: "zone-strip", role: "img", "aria-label": "Force along the trigger's travel" });
  const params = h("div", { class: "params" });
  const modeSelect = select<TriggerMode>(
    effect.mode,
    MODES.map((m) => [m, triggerModeName[m]]),
    (m) => set(defaultFor(m)),
  );

  let revision = 0;
  const drawZones = () => {
    const current = ++revision;
    void engine.triggerZones(effect).then((zones) => {
      if (current !== revision) return;
      clear(strip);
      for (const z of zones) {
        const zone = h("span", { class: z === 0 ? "zone is-empty" : "zone" });
        zone.style.setProperty("--force", String(z / 8));
        strip.append(zone);
      }
    }).catch(console.error);
  };

  // The preset the trigger is set to, if any, is marked.
  const same = (a: TriggerEffect, b: TriggerEffect) => {
    const x = a as unknown as Record<string, unknown>;
    const y = b as unknown as Record<string, unknown>;
    const keys = Object.keys(x);
    return keys.length === Object.keys(y).length && keys.every((k) => JSON.stringify(x[k]) === JSON.stringify(y[k]));
  };
  const chips = PRESETS.map((p) => h("button", { type: "button", class: "chip", onclick: () => set(structuredClone(p.effect)) }, p.name));
  const markPreset = () => chips.forEach((chip, i) => chip.setAttribute("aria-pressed", String(same(PRESETS[i].effect, effect))));

  const set = (next: TriggerEffect) => {
    effect = next;
    modeSelect.value = effect.mode;
    onChange(structuredClone(effect));
    draw();
  };

  const draw = () => {
    drawZones();
    markPreset();
    clear(params);
    const e = effect as unknown as Record<string, unknown>;
    for (const key of Object.keys(e)) {
      if (key === "mode") continue;
      const value = e[key];
      if (Array.isArray(value)) {
        params.append(arrayEditor(key, value as number[], () => set({ ...(effect as object) } as TriggerEffect)));
        continue;
      }
      const p = PARAMS[key];
      if (!p) continue;
      params.append(
        field(
          p.label,
          slider({
            value: value as number,
            min: p.min,
            max: p.max,
            unit: p.unit,
            onInput: (v) => {
              e[key] = v;
              onChange(structuredClone(effect));
              drawZones();
              markPreset();
            },
          }),
        ),
      );
    }
  };
  draw();

  const presets = h("div", { class: "presets", role: "group", "aria-label": "Ready-made effects" }, ...chips);

  return h("section", { class: "section trigger-editor" }, h("h2", { class: "section-title" }, title), presets, field("Effect", modeSelect), strip, params);
}

/** Ten small number inputs, for per-zone forces or raw bytes. */
function arrayEditor(key: string, values: number[], changed: () => void): HTMLElement {
  const max = key === "bytes" ? 255 : 8;
  const label = key === "bytes" ? "Effect bytes" : key === "strengths" ? "Resistance per zone (0–8)" : "Amplitude per zone (0–8)";
  const inputs = values.map((v, i) => {
    const input = h("input", { type: "number", class: "input input-tiny", min: 0, max, value: v, "aria-label": `${label}, ${i + 1}` });
    input.addEventListener("change", () => {
      values[i] = Math.max(0, Math.min(max, Number(input.value) || 0));
      input.value = String(values[i]);
      changed();
    });
    return input;
  });
  return h("div", { class: "field" }, h("span", { class: "field-label" }, label), h("div", { class: "array-row" }, ...inputs));
}
