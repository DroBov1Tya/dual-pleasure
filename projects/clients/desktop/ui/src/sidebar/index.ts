// The list of connected controllers, each with its link and battery, and the way to the
// app's own settings.

import { store } from "../app/state";
import type { ControllerInfo } from "../api/types";
import { clear, h, s } from "../ui/dom";
import { kindName, transportName } from "../ui/format";

export function renderSidebar(el: HTMLElement): void {
  clear(el);
  el.append(
    h("div", { class: "brand" }, h("span", { class: "brand-mark", "aria-hidden": "true" }), "Dual Pleasure"),
    h("h2", { class: "sidebar-title" }, store.controllers.length ? "Контроллеры" : "Нет контроллеров"),
  );
  const list = h("ul", { class: "pad-list" });
  for (const c of store.controllers) list.append(item(c));
  el.append(list);
  el.append(
    h(
      "button",
      {
        type: "button",
        class: "sidebar-settings",
        "aria-current": store.view === "app" ? "page" : undefined,
        onclick: () => store.open("app"),
      },
      "Настройки приложения",
    ),
  );
}

function item(c: ControllerInfo): HTMLElement {
  const active = store.view === "controller" && store.selected === c.id;
  return h(
    "li",
    null,
    h(
      "button",
      { type: "button", class: "pad-item", "aria-current": active ? "true" : undefined, onclick: () => store.select(c.id) },
      h("span", { class: "pad-item-name" }, kindName[c.kind]),
      h(
        "span",
        { class: "pad-item-meta" },
        h("span", { class: "dot dot-on", "aria-hidden": "true" }),
        `Подключён, ${transportName[c.transport]}`,
      ),
      battery(c),
    ),
  );
}

function battery(c: ControllerInfo): HTMLElement | null {
  const b = c.battery;
  if (!b) return null;
  const low = b.percent < 20 && b.charge === "discharging";
  const icon = s(
    "svg",
    { viewBox: "0 0 26 12", width: 26, height: 12, "aria-hidden": "true", class: "battery-icon" + (low ? " is-low" : "") },
    s("rect", { x: 0.5, y: 0.5, width: 22, height: 11, rx: 2.5, fill: "none", stroke: "currentColor" }),
    s("rect", { x: 23.5, y: 3.5, width: 2, height: 5, rx: 1, fill: "currentColor" }),
    s("rect", { x: 2, y: 2, width: (19 * b.percent) / 100, height: 8, rx: 1.5, fill: "currentColor" }),
  );
  const label = b.charge === "full" ? "100%" : `${b.percent}%${b.charge === "charging" ? " ⚡" : ""}`;
  return h("span", { class: "pad-item-battery", title: "Заряд" }, icon, label);
}
