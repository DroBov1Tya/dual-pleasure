// The frame of the window: controllers on the left; on the right, the open controller's
// summary (its battery large, its state, quick actions), its tabs and the open tab's page.

import { engine } from "../api/engine";
import type { ControllerInfo } from "../api/types";
import { pagesFor, renderAppSettings, renderEmpty } from "../pages";
import { renderSidebar } from "../sidebar";
import { clear, h } from "../ui/dom";
import { kindName, shortId, targetName, transportName } from "../ui/format";
import { icon, type IconName } from "../ui/icons";
import { applyPadGlow } from "./accent";
import { store } from "./state";
import { onThemeChange } from "./theme";

export function mountShell(root: HTMLElement): void {
  const sidebar = h("aside", { class: "sidebar" });
  const main = h("main", { class: "main" });
  const inner = h("div", { class: "main-inner" });
  main.append(inner);
  root.append(sidebar, main);

  // Re-render only when what is shown changes, so pages keep their controls while battery
  // and other state tick along (the summary updates in place).
  let shown = "";
  let summary: HTMLElement | null = null;
  let cleanup: (() => void) | null = null;

  const render = () => {
    renderSidebar(sidebar);
    const c = store.current;
    const key = store.view === "app" ? "app" : c ? `${c.id}/${store.tab}/${c.kind}` : "empty";
    if (key === shown) {
      if (c && summary) fillSummary(summary, c);
      return;
    }
    shown = key;
    cleanup?.();
    cleanup = null;
    clear(inner);
    summary = null;
    main.scrollTop = 0;
    if (store.view === "app") {
      inner.append(renderAppSettings());
      return;
    }
    if (!c) {
      applyPadGlow(null);
      inner.append(renderEmpty());
      return;
    }
    const pages = pagesFor(c.kind);
    if (!pages.some((p) => p.id === store.tab)) store.tab = pages[0].id;
    summary = h("header", { class: "summary" });
    fillSummary(summary, c);
    const tabs = h(
      "nav",
      { class: "segmented tabs", role: "tablist", "aria-label": "Controller sections" },
      ...pages.map((p) =>
        h(
          "button",
          {
            type: "button",
            role: "tab",
            "aria-selected": String(p.id === store.tab),
            onclick: () => store.open("controller", p.id),
          },
          p.title,
        ),
      ),
    );
    const body = h("div", { class: "page" });
    inner.append(summary, tabs, body);
    const page = pages.find((p) => p.id === store.tab)!;
    void Promise.resolve(page.render(body, c)).then((stop) => {
      if (stop) cleanup = stop;
    });
  };

  store.subscribe(render);
  onThemeChange(() => renderSidebar(sidebar));
  store.onTelemetry((t) => applyPadGlow(t.feedback.light));
  render();
}

/** The account-style summary: who the pad is, its battery large, its state, quick actions. */
function fillSummary(el: HTMLElement, c: ControllerInfo): void {
  clear(el);
  const b = c.battery;
  const pages = pagesFor(c.kind).map((p) => p.id);
  const caption = !b
    ? c.kind === "xbox"
      ? "Battery not reported"
      : "Battery level arrives with the first report"
    : b.charge === "full"
      ? "Battery, fully charged"
      : b.charge === "charging"
        ? "Battery, charging"
        : b.percent < 20
          ? "Battery low, charge soon"
          : "Battery";

  const pills: HTMLElement[] = [pill(c.transport === "bluetooth" ? "bluetooth" : c.transport === "usb" ? "usb" : "link", transportName[c.transport])];
  const e = c.emulation;
  if (e.state === "active") pills.push(pill("layers", `As ${targetName[e.detail]}`, "positive"));
  if (e.state === "starting") pills.push(pill("layers", `${targetName[e.detail]}, connecting`));
  if (e.state === "failed") pills.push(pill("alert", "Emulation off: see Emulation", "warning"));
  if (c.hiding_problem) pills.push(pill("alert", "Games see this controller twice", "warning"));
  if (c.player !== null) pills.push(pill("gamepad", `Player ${c.player + 1}`));

  const actions: [IconName, string, () => void][] = [["vibrate", "Rumble", () => void engine.testRumble(c.id, 220, 220, 700).catch(() => {})]];
  if (pages.includes("lighting")) actions.push(["bulb", "Lighting", () => store.open("controller", "lighting")]);
  if (pages.includes("triggers")) actions.push(["trigger", "Triggers", () => store.open("controller", "triggers")]);
  if (pages.includes("emulation")) actions.push(["layers", "Emulation", () => store.open("controller", "emulation")]);

  el.append(
    h(
      "div",
      { class: "summary-who" },
      h("span", { class: "avatar avatar-lg avatar-glow" }, icon("gamepad", 26)),
      h("div", null, h("h1", { class: "summary-name" }, kindName[c.kind]), h("p", { class: "summary-id" }, shortId(c.id))),
    ),
    h(
      "div",
      { class: "summary-figure" },
      h("span", { class: "summary-number" }, b ? String(b.charge === "full" ? 100 : b.percent) : "—"),
      b ? h("span", { class: "summary-unit" }, "%") : null,
    ),
    h("p", { class: "summary-caption" + (b && b.percent < 20 && b.charge === "discharging" ? " is-low" : "") }, caption),
    h("div", { class: "pills" }, ...pills),
    h(
      "div",
      { class: "actions" },
      ...actions.map(([name, label, run]) =>
        h("button", { type: "button", class: "action", onclick: run }, h("span", { class: "action-circle" }, icon(name, 22)), h("span", { class: "action-label" }, label)),
      ),
    ),
  );
}

function pill(name: IconName, text: string, tone: "neutral" | "positive" | "warning" = "neutral"): HTMLElement {
  return h("span", { class: `pill pill-${tone}` }, icon(name, 14), text);
}
