// Form controls the pages are made of. Each takes the current value and reports changes.

import { originOf, type Origin } from "../app/theme";
import { h } from "./dom";
import { icon } from "./icons";

export function field(label: string, control: HTMLElement, hint?: string): HTMLElement {
  // A slider sits under its label with its value opposite; any other control sits beside it.
  const kind = control.classList.contains("slider") ? "field-slider" : "field-inline";
  return h("label", { class: `field ${kind}` }, h("span", { class: "field-label" }, label), control, hint ? h("span", { class: "field-hint" }, hint) : null);
}

export function slider(opts: {
  value: number;
  min: number;
  max: number;
  step?: number;
  unit?: string;
  format?: (v: number) => string;
  onInput: (v: number) => void;
}): HTMLElement {
  const fmt = opts.format ?? ((v: number) => `${v}${opts.unit ?? ""}`);
  const out = h("output", { class: "slider-value" }, fmt(opts.value));
  const input = h("input", {
    type: "range",
    min: opts.min,
    max: opts.max,
    step: opts.step ?? 1,
    value: opts.value,
  });
  const paint = () => {
    const t = (Number(input.value) - opts.min) / (opts.max - opts.min);
    input.style.setProperty("--fill", `${t * 100}%`);
  };
  paint();
  input.addEventListener("input", () => {
    const v = Number(input.value);
    out.textContent = fmt(v);
    paint();
    opts.onInput(v);
  });
  return h("div", { class: "slider" }, input, out);
}

export function toggle(value: boolean, onChange: (v: boolean) => void, disabled = false): HTMLElement {
  const input = h("input", { type: "checkbox", role: "switch", disabled });
  input.checked = value;
  input.addEventListener("change", () => onChange(input.checked));
  return h("span", { class: "switch" }, input, h("span", { class: "switch-track", "aria-hidden": "true" }));
}

export function toggleRow(label: string, value: boolean, onChange: (v: boolean) => void, hint?: string, disabled = false): HTMLElement {
  return h(
    "label",
    { class: "toggle-row" + (disabled ? " is-disabled" : "") },
    h("span", { class: "toggle-text" }, h("span", { class: "field-label" }, label), hint ? h("span", { class: "field-hint" }, hint) : null),
    toggle(value, onChange, disabled),
  );
}

export function select<T extends string>(value: T, options: [T, string][], onChange: (v: T) => void): HTMLSelectElement {
  const el = h("select", { class: "select" });
  for (const [v, label] of options) {
    const o = h("option", { value: v }, label);
    if (v === value) o.selected = true;
    el.appendChild(o);
  }
  el.addEventListener("change", () => onChange(el.value as T));
  return el;
}

/** A row of mutually exclusive choices, each with a title and a line of explanation. */
export function choices<T extends string>(
  value: T,
  options: { value: T; title: string; text: string }[],
  onChange: (v: T, origin: Origin) => void,
): HTMLElement {
  const name = `choice-${Math.random().toString(36).slice(2)}`;
  return h(
    "div",
    { class: "choices", role: "radiogroup" },
    ...options.map((o) => {
      const input = h("input", { type: "radio", name, value: o.value });
      input.checked = o.value === value;
      const check = h("span", { class: "choice-check", "aria-hidden": "true" }, icon("check", 14));
      input.addEventListener("change", () => input.checked && onChange(o.value, originOf(check)));
      return h(
        "label",
        { class: "choice" },
        input,
        check,
        h("span", { class: "choice-title" }, o.title),
        h("span", { class: "choice-text" }, o.text),
      );
    }),
  );
}

export function button(label: string, onClick: () => void, kind: "primary" | "plain" = "plain"): HTMLButtonElement {
  return h("button", { type: "button", class: `button button-${kind}`, onclick: onClick }, label);
}

export function section(title: string, ...children: (HTMLElement | null)[]): HTMLElement {
  return h("section", { class: "section" }, h("h2", { class: "section-title" }, title), ...children);
}

export function note(text: string, tone: "info" | "warn" = "info"): HTMLElement {
  return h("p", { class: `note note-${tone}` }, h("span", { class: "note-icon" }, icon(tone === "warn" ? "alert" : "info", 16)), h("span", null, text));
}
