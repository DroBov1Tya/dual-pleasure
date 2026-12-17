// Everything known about one controller, in one place: what it is, how it is connected,
// its power, what games see of it, and its haptics. Live, with values ready to copy.

import { store } from "../../app/state";
import type { ControllerInfo, Telemetry } from "../../api/types";
import { clear, h } from "../../ui/dom";
import { section } from "../../ui/fields";
import { batteryText, emulationText, hapticsText, kindName, shortId, transportName } from "../../ui/format";
import { icon } from "../../ui/icons";

const hex4 = (n: number) => `0x${n.toString(16).toUpperCase().padStart(4, "0")}`;

function since(ms: number): string {
  if (!ms) return "—";
  const s = Math.max(0, Math.floor((Date.now() - ms) / 1000));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  return h ? `${h} h ${m} min` : m ? `${m} min ${sec} s` : `${sec} s`;
}

/** A row: label, value, and a copy button for values worth copying. */
function row(label: string, value: string | null | undefined, copy = false): HTMLElement {
  const shown = value && value.length ? value : "—";
  const dd = h("dd", null, h("span", { class: "detail-value" }, shown));
  if (copy && value) {
    const button = h(
      "button",
      {
        type: "button",
        class: "copy-button",
        "aria-label": `Copy ${label.toLowerCase()}`,
        title: "Copy",
        onclick: () => {
          void navigator.clipboard.writeText(value).then(() => {
            button.classList.add("is-done");
            window.setTimeout(() => button.classList.remove("is-done"), 1200);
          });
        },
      },
      icon("copy", 15),
      icon("check", 15),
    );
    dd.append(button);
  }
  return h("div", null, h("dt", null, label), dd);
}

export function renderDetails(el: HTMLElement, info: ControllerInfo): () => void {
  const body = h("div", { class: "details-grid" });
  el.append(body);
  let telemetry: Telemetry | null = store.telemetry;

  const draw = () => {
    const c = store.controllers.find((x) => x.id === info.id) ?? info;
    const d = c.details;
    const e = c.emulation;
    clear(body);
    body.append(
      section(
        "Device",
        h(
          "dl",
          { class: "facts" },
          row("Name", d.name ?? kindName[c.kind]),
          row("Model", kindName[c.kind]),
          row("Manufacturer", d.manufacturer),
          row("Vendor ID", d.vendor_id ? hex4(d.vendor_id) : null, true),
          row("Product ID", d.product_id ? hex4(d.product_id) : null, true),
          row("Controller ID", shortId(c.id), true),
          row("Serial number", d.serial, true),
          row("Firmware", d.firmware),
          c.kind === "generic" ? row("Read as", d.layout ?? "waiting for the first report") : null,
        ),
      ),
      section(
        "Connection",
        h(
          "dl",
          { class: "facts" },
          row("Status", "Connected"),
          row("Link", transportName[c.transport]),
          row("Connected for", since(d.connected_at_ms)),
          row("Report rate", telemetry?.report_rate ? `${telemetry.report_rate} Hz` : "—"),
          row("Player slot", c.player !== null ? String(c.player + 1) : null),
          row("Device path", d.path, true),
        ),
      ),
      section(
        "Power",
        h("dl", { class: "facts" }, row("Battery", batteryText(c.battery)), row("Charging", c.battery ? (c.battery.charge === "discharging" ? "No" : "Yes") : null)),
      ),
      section(
        "What games see",
        h(
          "dl",
          { class: "facts" },
          row("Emulation", emulationText(c)),
          row("Virtual device", e.state === "active" && d.virtual_port !== null ? `usbip-win2 port ${d.virtual_port}` : null),
          row("Real controller hidden", c.kind === "xbox" ? null : c.hidden ? "Yes" : "No"),
          row("Problem", c.hiding_problem),
          row("Haptics from sound", c.kind === "dual_sense" || c.kind === "dual_sense_edge" ? hapticsText(c.haptics) : null),
        ),
      ),
    );
  };

  draw();
  const stopStore = store.subscribe(draw);
  const stopTelemetry = store.onTelemetry((t) => {
    telemetry = t;
  });
  // Durations and the report rate move on their own.
  const timer = window.setInterval(draw, 1000);
  return () => {
    stopStore();
    stopTelemetry();
    window.clearInterval(timer);
  };
}
