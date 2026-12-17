// Emulation: which virtual pad games see, whether the real one is hidden from them, and
// how the sticks and touchpad map onto it.

import { engine } from "../../api/engine";
import { store } from "../../app/state";
import type { ControllerInfo, EmulationTarget, TouchpadClick } from "../../api/types";
import { driverText } from "../../ui/format";
import { choices, field, note, section, select, slider, toggleRow } from "../../ui/fields";

export async function renderEmulation(el: HTMLElement, info: ControllerInfo): Promise<void> {
  const [settings, status] = await Promise.all([store.loadSettings(info.id), engine.systemStatus()]);
  const edit = (f: () => void) => store.edit(info.id, f);
  const isDualSense = info.kind === "dual_sense" || info.kind === "dual_sense_edge";
  const wiredNote = note(
    `Нужны драйверы usbip-win2 (${driverText(status.usbip)}) и HidHide (${driverText(status.hidhide)}); настоящий контроллер скрывается от игр автоматически, поэтому запустите приложение от имени администратора. Контроллер должен быть подключён по Bluetooth. usbip-win2: https://github.com/vadimgrn/usbip-win2/releases`,
    status.usbip.state === "ready" && status.hidhide.state === "ready" ? "info" : "warn",
  );
  wiredNote.hidden = settings.emulation !== "dual_sense";

  if (status.vigem.state !== "ready") {
    el.append(
      note(
        status.vigem.state === "missing"
          ? "ViGEmBus не установлен, поэтому виртуальный геймпад не создаётся. Установите его с https://github.com/nefarius/ViGEmBus/releases и перезапустите приложение."
          : `ViGEmBus недоступен: ${status.vigem.state === "error" ? status.vigem.detail : "нужна Windows"}.`,
        "warn",
      ),
    );
  }

  el.append(
    section(
      "Каким геймпадом видят игры",
      choices<EmulationTarget>(
        settings.emulation,
        [
          { value: "xbox360", title: "Xbox 360", text: "Работает почти во всех играх для ПК. Вибрация из игры передаётся на контроллер." },
          { value: "dual_shock4", title: "DualShock 4", text: "Для игр и Steam с поддержкой PlayStation: гироскоп, тачпад и цвет подсветки от игры." },
          ...(isDualSense
            ? [
                {
                  value: "dual_sense" as const,
                  title: "Проводной DualSense",
                  text: "Для игр с поддержкой DualSense по Bluetooth: игра видит контроллер на кабеле, тактильная отдача и адаптивные триггеры работают без провода.",
                },
              ]
            : []),
          { value: "off", title: "Без эмуляции", text: "Для игр с родной поддержкой DualSense по кабелю: отдача и триггеры от самой игры." },
        ],
        (v) => {
          edit(() => (settings.emulation = v));
          wiredNote.hidden = v !== "dual_sense";
        },
      ),
      wiredNote,
      toggleRow(
        "Скрыть настоящий контроллер от игр",
        settings.hide_from_games,
        (v) => edit(() => (settings.hide_from_games = v)),
        status.hidhide.state === "ready"
          ? "Игры увидят только виртуальный геймпад, без двойного ввода. Нужен запуск от имени администратора."
          : "Нужен HidHide: https://github.com/nefarius/HidHide/releases",
        status.hidhide.state !== "ready",
      ),
    ),
    section(
      "Стики и тачпад",
      field("Мёртвая зона левого стика", slider({ value: settings.sticks.left_deadzone, min: 0, max: 50, unit: "%", onInput: (v) => edit(() => (settings.sticks.left_deadzone = v)) })),
      field("Мёртвая зона правого стика", slider({ value: settings.sticks.right_deadzone, min: 0, max: 50, unit: "%", onInput: (v) => edit(() => (settings.sticks.right_deadzone = v)) })),
      field(
        "Нажатие на тачпад в Xbox 360",
        select<TouchpadClick>(
          settings.touchpad_click,
          [
            ["back", "Кнопка Back"],
            ["guide", "Кнопка Guide"],
            ["none", "Ничего"],
          ],
          (v) => edit(() => (settings.touchpad_click = v)),
        ),
      ),
    ),
  );
}
