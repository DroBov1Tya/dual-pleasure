// The frame of the window: controllers on the left; on the right, the open controller's
// header, its tabs and the page of the open tab.

import { clear, h } from "../ui/dom";
import { batteryText, kindName, shortId, transportName } from "../ui/format";
import { renderSidebar } from "../sidebar";
import { pagesFor, renderAppSettings, renderEmpty } from "../pages";
import { applyAccent } from "./accent";
import { store } from "./state";

export function mountShell(root: HTMLElement): void {
  const sidebar = h("aside", { class: "sidebar" });
  const main = h("main", { class: "main" });
  root.append(sidebar, main);

  // Re-render only when what is shown changes, so pages keep their controls while battery
  // and other state tick along (the header updates in place).
  let shown = "";
  let header: HTMLElement | null = null;
  let cleanup: (() => void) | null = null;

  const render = () => {
    renderSidebar(sidebar);
    const c = store.current;
    const key = store.view === "app" ? "app" : c ? `${c.id}/${store.tab}/${c.kind}` : "empty";
    if (key === shown) {
      if (c && header) updateHeader(header);
      return;
    }
    shown = key;
    cleanup?.();
    cleanup = null;
    clear(main);
    header = null;
    if (store.view === "app") {
      main.append(renderAppSettings());
      return;
    }
    if (!c) {
      applyAccent(null);
      main.append(renderEmpty());
      return;
    }
    const pages = pagesFor(c.kind);
    if (!pages.some((p) => p.id === store.tab)) store.tab = pages[0].id;
    header = h("header", { class: "pad-header" });
    updateHeader(header);
    const tabs = h(
      "nav",
      { class: "tabs", role: "tablist" },
      ...pages.map((p) =>
        h(
          "button",
          {
            type: "button",
            role: "tab",
            class: "tab",
            "aria-selected": String(p.id === store.tab),
            onclick: () => store.open("controller", p.id),
          },
          p.title,
        ),
      ),
    );
    const body = h("div", { class: "page" });
    main.append(header, tabs, body);
    const page = pages.find((p) => p.id === store.tab)!;
    void Promise.resolve(page.render(body, c)).then((stop) => {
      if (stop) cleanup = stop;
    });
  };

  store.subscribe(render);
  store.onTelemetry((t) => applyAccent(t.feedback.light));
  render();
}

function updateHeader(header: HTMLElement): void {
  const c = store.current;
  if (!c) return;
  clear(header);
  header.append(
    h("div", { class: "pad-title" }, h("h1", null, kindName[c.kind]), h("span", { class: "pad-id" }, shortId(c.id))),
    h(
      "dl",
      { class: "pad-facts" },
      h("div", null, h("dt", null, "Connection"), h("dd", null, transportName[c.transport])),
      h("div", null, h("dt", null, "Battery"), h("dd", null, batteryText(c.battery))),
      c.player !== null ? h("div", null, h("dt", null, "Player"), h("dd", null, String(c.player + 1))) : null,
    ),
  );
}
