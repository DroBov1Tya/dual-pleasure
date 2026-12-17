// The app's own preferences and the state of the drivers it relies on.

import { engine } from "../../api/engine";
import type { AppSettings } from "../../api/types";
import { h } from "../../ui/dom";
import { field, note, section, toggleRow } from "../../ui/fields";
import { driverText } from "../../ui/format";

const VIGEM_URL = "https://github.com/nefarius/ViGEmBus/releases";
const HIDHIDE_URL = "https://github.com/nefarius/HidHide/releases";

export function renderAppSettings(): HTMLElement {
  const el = h("div", { class: "page page-app" }, h("h1", { class: "page-title" }, "Настройки приложения"));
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
      "Окно",
      toggleRow("Сворачивать в трей при закрытии", app.close_to_tray, (v) => edit((a) => (a.close_to_tray = v)), "Контроллеры продолжают работать, пока приложение в трее."),
      toggleRow("Запускаться свёрнутым", app.start_minimized, (v) => edit((a) => (a.start_minimized = v))),
    ),
    section(
      "Моды для игр",
      toggleRow(
        "Принимать команды модов",
        app.remote_api.enabled,
        (v) => edit((a) => (a.remote_api.enabled = v)),
        "Моды задают эффекты триггеров, подсветку и вибрацию по UDP на 127.0.0.1. Понимает и моды, написанные для DualSenseX.",
      ),
      field("Порт", port, status.remote_api_port ? `Сейчас слушает порт ${status.remote_api_port}.` : "Сейчас не слушает."),
    ),
    section(
      "Драйверы",
      h(
        "dl",
        { class: "facts" },
        h("div", null, h("dt", null, "ViGEmBus"), h("dd", null, driverText(status.vigem))),
        h("div", null, h("dt", null, "HidHide"), h("dd", null, driverText(status.hidhide))),
        h("div", null, h("dt", null, "usbip-win2"), h("dd", null, driverText(status.usbip))),
        h("div", null, h("dt", null, "Файл настроек"), h("dd", { class: "mono-path" }, status.settings_path)),
      ),
      status.vigem.state === "missing" ? note(`Без ViGEmBus эмуляция Xbox 360 и DualShock 4 не работает. Установите его: ${VIGEM_URL}`, "warn") : null,
      status.hidhide.state === "missing" ? note(`HidHide нужен, чтобы скрывать настоящий геймпад от игр и не получать двойной ввод: ${HIDHIDE_URL}`) : null,
    ),
  );
}
