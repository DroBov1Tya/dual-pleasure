import { engine } from "../api/engine";
import type { ControllerInfo } from "../api/types";
import { pagesFor, renderAppSettings, renderEmpty } from "../pages";
import { renderSidebar } from "../sidebar";
import { append, clear, h } from "../ui/dom";
import { kindName, targetName, transportName } from "../ui/format";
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
  // Where the tabs' thumb last sat, so it slides to the newly opened tab; and whether the
  // keyboard moved it, so focus follows.
  let thumbFrom: { x: number; w: number } | null = null;
  let focusTab = false;
  let watchTabs: ResizeObserver | null = null;

  const render = () => {
    renderSidebar(sidebar);
    const c = store.current;
    const nativeUsb = c?.emulation.state === "native" && c.transport === "usb";
    const key = store.view === "app" ? "app" : c ? `${c.id}/${store.tab}/${c.kind}/${c.transport}/${nativeUsb}` : "empty";
    if (key === shown) {
      if (c && summary) fillSummary(summary, c);
      return;
    }
    const sameController = c !== null && shown.startsWith(`${c.id}/`);
    shown = key;
    cleanup?.();
    cleanup = null;
    watchTabs?.disconnect();
    watchTabs = null;
    clear(inner);
    summary = null;
    main.scrollTop = 0;
    main.dataset.view = store.view === "app" ? "app" : c ? "controller" : "empty";
    if (store.view === "app") {
      thumbFrom = null;
      inner.append(renderAppSettings());
      return;
    }
    if (!c) {
      thumbFrom = null;
      applyPadGlow(null);
      inner.append(renderEmpty());
      return;
    }
    const pages = pagesFor(c.kind).filter(p => !nativeUsb || ["controller", "emulation", "details"].includes(p.id));
    if (!pages.some((p) => p.id === store.tab)) store.tab = pages[0].id;
    const page = pages.find((p) => p.id === store.tab)!;
    summary = h("header", { class: "summary" });
    fillSummary(summary, c);

    const step = (by: number) => {
      const at = pages.findIndex((p) => p.id === store.tab);
      focusTab = true;
      store.open("controller", pages[(at + by + pages.length) % pages.length].id);
    };
    const thumb = h("span", { class: "segmented-thumb", "aria-hidden": "true" });
    const tabs = h(
      "nav",
      {
        class: "segmented tabs",
        role: "tablist",
        "aria-label": "Controller sections",
        onkeydown: (e: KeyboardEvent) => {
          if (e.key === "ArrowRight") step(1);
          else if (e.key === "ArrowLeft") step(-1);
          else if (e.key === "Home") step(-pages.findIndex((p) => p.id === store.tab));
          else if (e.key === "End") step(pages.length - 1 - pages.findIndex((p) => p.id === store.tab));
          else return;
          e.preventDefault();
        },
      },
      thumb,
      ...pages.map((p) =>
        h(
          "button",
          {
            type: "button",
            role: "tab",
            id: `tab-${p.id}`,
            "aria-selected": String(p.id === store.tab),
            "aria-controls": "tab-panel",
            tabindex: p.id === store.tab ? 0 : -1,
            onclick: () => store.open("controller", p.id),
          },
          p.title,
        ),
      ),
    );
    const body = h("div", { class: "page", id: "tab-panel", role: "tabpanel", "aria-labelledby": `tab-${page.id}` });
    inner.append(summary, tabs, body);

    // The thumb starts where it was and slides under the open tab.
    const selected = tabs.querySelector<HTMLElement>('[aria-selected="true"]')!;
    const place = (x: number, w: number) => {
      thumb.style.width = `${w}px`;
      thumb.style.transform = `translateX(${x}px)`;
    };
    const settle = () => {
      thumbFrom = { x: selected.offsetLeft, w: selected.offsetWidth };
      place(thumbFrom.x, thumbFrom.w);
    };
    if (thumbFrom && sameController) {
      thumb.style.transition = "none";
      place(thumbFrom.x, thumbFrom.w);
      void thumb.offsetWidth;
      thumb.style.transition = "";
    } else {
      thumb.style.transition = "none";
      requestAnimationFrame(() => (thumb.style.transition = ""));
    }
    settle();
    watchTabs = new ResizeObserver(settle);
    watchTabs.observe(tabs);
    if (focusTab) selected.focus();
    focusTab = false;

    void Promise.resolve(page.render(body, c)).then((stop) => {
      if (stop && body.isConnected) cleanup = stop;
      else if (stop) stop();
    });
  };

  store.subscribe(render);
  onThemeChange(() => renderSidebar(sidebar));
  store.onTelemetry((t) => applyPadGlow(t.feedback.light));
  render();
}


function fillSummary(el: HTMLElement, c: ControllerInfo): void {
  clear(el);
  const b = c.battery;
  const low = b !== null && b.percent < 20 && b.charge === "discharging";
  const percent = b ? (b.charge === "full" ? 100 : b.percent) : null;
  const caption = !b
    ? c.kind === "xbox"
      ? "Battery not reported"
      : "Battery level arrives with the first report"
    : b.charge === "full"
      ? "Battery, fully charged"
      : b.charge === "charging"
        ? "Battery, charging"
        : low
          ? "Battery low, charge soon"
          : "Battery";

  const pills: HTMLElement[] = [pill(c.transport === "bluetooth" ? "bluetooth" : c.transport === "usb" ? "usb" : "link", transportName[c.transport])];
  const e = c.emulation;
  const nativeUsb = e.state === "native" && c.transport === "usb";
  if (nativeUsb) pills.push(pill("layers", "Native USB", "positive"));
  if (e.state === "active") pills.push(pill("layers", `As ${targetName[e.detail]}`, "positive"));
  if (e.state === "starting") pills.push(pill("layers", `${targetName[e.detail]}, connecting`));
  if (e.state === "failed") pills.push(pill("alert", "Emulation failed", "warning"));
  if (c.hiding_problem) pills.push(pill("alert", "Check HidHide", "warning"));
  if (c.player !== null) pills.push(pill("player", `Player ${c.player + 1}`));

  const level = h("span", { class: "battery-level", style: { width: `${percent ?? 0}%` } });
  const test = h("button", { type: "button", class: "rumble-test" }, icon("vibrate", 17), "Test rumble");
  test.addEventListener("click", () => {
    void engine.testRumble(c.id, 220, 220, 700).catch(console.error);
    test.classList.remove("is-buzzing");
    void test.offsetWidth;
    test.classList.add("is-buzzing");
  });
  append(el, [
    h("h1", { class: "summary-name" }, kindName[c.kind]),
    h("div", { class: "pills" }, ...pills),
    b ? h("span", { class: "summary-caption" + (low ? " is-low" : ""), title: caption },
      h("span", { class: "battery", "aria-hidden": "true" }, level),
      b.charge === "charging" ? icon("bolt", 14) : null, `${percent}%`) : null,
    nativeUsb ? null : test,
  ]);
}

function pill(name: IconName, text: string, tone: "neutral" | "positive" | "warning" = "neutral"): HTMLElement {
  return h("span", { class: `pill pill-${tone}` }, icon(name, 14), text);
}
