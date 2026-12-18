// What the window shows before any controller is connected.

import { engine } from "../../api/engine";
import { h } from "../../ui/dom";
import { driverText } from "../../ui/format";
import { controllerImage } from "../../ui/controller";

export function renderEmpty(): HTMLElement {
  const drivers = h("dl", { class: "facts" });
  engine
    .systemStatus()
    .then((st) => {
      drivers.append(
        h("div", null, h("dt", null, "usbip-win2"), h("dd", null, driverText(st.usbip))),
        h("div", null, h("dt", null, "HidHide"), h("dd", null, driverText(st.hidhide))),
      );
    })
    .catch(() => {});
  return h(
    "div",
    { class: "empty" },
    h("div", { class: "empty-art", "aria-hidden": "true" }, controllerImage("dual_sense", 78)),
    h("h1", null, "Connect a controller"),
    h(
      "p",
      null,
      "Connect a DualSense, DualSense Edge or DualShock 4 by USB or Bluetooth. Xbox controllers show up here on their own. The controller's page opens as soon as it connects.",
    ),
    drivers,
  );
}
