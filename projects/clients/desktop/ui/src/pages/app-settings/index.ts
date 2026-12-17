// The app's own preferences and the state of the drivers it relies on.

import { engine } from "../../api/engine";
import type { AppSettings } from "../../api/types";
import { h } from "../../ui/dom";
import { field, note, section, toggleRow } from "../../ui/fields";
import { themeChoice, setTheme, type ThemeChoice } from "../../app/theme";
import { driverText } from "../../ui/format";
import { choices } from "../../ui/fields";

const VIGEM_URL = "https://github.com/nefarius/ViGEmBus/releases";
const HIDHIDE_URL = "https://github.com/nefarius/HidHide/releases";

export function renderAppSettings(): HTMLElement {
  const el = h("div", { class: "page page-app" }, h("h1", { class: "page-title" }, "App settings"));
  void fill(el);
  return el;
}

async function fill(el: HTMLElement): Promise<void> {
  const [app, status] = await Promise.all([engine.appSettings(), engine.systemStatus()]);
  const save = () => engine.setAppSettings(app).catch((err) => console.error(err));
  const edit = (f: (a: AppSettings) => void) => {
    f(app);
    void save();
  };

  const port = h("input", { type: "number", class: "input", min: 1024, max: 65535, value: app.remote_api.port });
  port.addEventListener("change", () => edit((a) => (a.remote_api.port = Number(port.value) || 6969)));

  el.append(
    section(
      "Appearance",
      choices<ThemeChoice>(
        themeChoice(),
        [
          { value: "dark", title: "Dark", text: "The default. Easy on the eyes in a dark room." },
          { value: "light", title: "Light", text: "Bright surfaces with dark text." },
          { value: "system", title: "Match the system", text: "Follows the light or dark setting of your OS." },
        ],
        (v, origin) => setTheme(v, origin),
      ),
    ),
    section(
      "Window",
      toggleRow("Close to the tray", app.close_to_tray, (v) => edit((a) => (a.close_to_tray = v)), "Controllers keep working while the app is in the tray."),
      toggleRow("Start minimized", app.start_minimized, (v) => edit((a) => (a.start_minimized = v))),
    ),
    section(
      "Game mods",
      toggleRow(
        "Accept commands from mods",
        app.remote_api.enabled,
        (v) => edit((a) => (a.remote_api.enabled = v)),
        "Mods set trigger effects, lights and rumble over UDP on 127.0.0.1. Mods made for DualSenseX work too.",
      ),
      field("Port", port, status.remote_api_port ? `Listening on port ${status.remote_api_port}.` : "Not listening."),
    ),
    section(
      "Drivers",
      h(
        "dl",
        { class: "facts" },
        h("div", null, h("dt", null, "ViGEmBus"), h("dd", null, driverText(status.vigem))),
        h("div", null, h("dt", null, "HidHide"), h("dd", null, driverText(status.hidhide))),
        h("div", null, h("dt", null, "usbip-win2"), h("dd", null, driverText(status.usbip))),
        h("div", null, h("dt", null, "Settings file"), h("dd", { class: "mono-path" }, status.settings_path)),
      ),
      status.vigem.state === "missing" ? note(`Xbox 360 and DualShock 4 emulation need ViGEmBus. Install it: ${VIGEM_URL}`, "warn") : null,
      status.hidhide.state === "missing" ? note(`HidHide hides the real controller from games so input is not doubled: ${HIDHIDE_URL}`) : null,
    ),
  );
}
