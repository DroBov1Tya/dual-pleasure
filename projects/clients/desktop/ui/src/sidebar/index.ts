import { controllerImage } from "../ui/controller";
import logo from "../../../icons/128x128.png";
// The list of connected controllers, the theme switch, and the way to the app's settings.

import { store } from "../app/state";
import { originOf, setTheme, themeChoice, type ThemeChoice } from "../app/theme";
import type { ControllerInfo } from "../api/types";
import { clear, h } from "../ui/dom";
import { kindName, transportName } from "../ui/format";
import { icon, type IconName } from "../ui/icons";

export function renderSidebar(el: HTMLElement): void {
  clear(el);
  el.append(h("div", { class: "brand" }, h("img", { class: "brand-mark", src: logo, width: 28, height: 28, alt: "" }), "Dual Pleasure"));
  el.append(h("p", { class: "sidebar-label" }, "Controllers"));
  if (store.controllers.length === 0) {
    el.append(h("p", { class: "sidebar-empty" }, "None connected yet."));
  } else {
    const list = h("ul", { class: "pad-list" });
    for (const c of store.controllers) list.append(item(c));
    el.append(list);
  }
  el.append(
    h(
      "div",
      { class: "sidebar-foot" },
      themeSwitch(() => renderSidebar(el)),
      h(
        "button",
        {
          type: "button",
          class: "nav-row",
          "aria-current": store.view === "app" ? "page" : undefined,
          onclick: () => store.open("app"),
        },
        h("span", { class: "nav-row-icon" }, icon("settings", 18)),
        "Settings",
      ),
    ),
  );
}

function item(c: ControllerInfo): HTMLElement {
  const active = store.view === "controller" && store.selected === c.id;
  const b = c.battery;
  const low = b !== null && b.percent < 20 && b.charge === "discharging";
  return h(
    "li",
    null,
    h(
      "button",
      { type: "button", class: "pad-item", "aria-current": active ? "true" : undefined, onclick: () => store.select(c.id) },
      h("span", { class: "avatar" }, controllerImage(c.kind, 32), h("span", { class: "avatar-dot", "aria-hidden": "true" })),
      h(
        "span",
        { class: "pad-item-text" },
        h("span", { class: "pad-item-name" }, kindName[c.kind]),
        h("span", { class: "pad-item-meta" }, transportName[c.transport]),
      ),
      b
        ? h(
            "span",
            { class: "pad-item-battery" + (low ? " is-low" : ""), title: "Battery" },
            b.charge !== "discharging" ? icon("bolt", 13) : null,
            `${b.charge === "full" ? 100 : b.percent}%`,
          )
        : null,
    ),
  );
}

const THEMES: [ThemeChoice, IconName, string][] = [
  ["dark", "moon", "Dark theme"],
  ["light", "sun", "Light theme"],
  ["system", "monitor", "Match the system"],
];

export function themeSwitch(changed: () => void): HTMLElement {
  const current = themeChoice();
  return h(
    "div",
    { class: "theme-switch", role: "radiogroup", "aria-label": "Theme" },
    ...THEMES.map(([value, name, label]) =>
      h(
        "button",
        {
          type: "button",
          role: "radio",
          "aria-checked": String(value === current),
          "aria-label": label,
          title: label,
          onclick: (e: MouseEvent) => {
            setTheme(value, originOf(e.currentTarget as Element));
            changed();
          },
        },
        icon(name, 16),
      ),
    ),
  );
}
