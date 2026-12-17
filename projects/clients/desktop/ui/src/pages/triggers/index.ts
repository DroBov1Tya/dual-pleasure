// Adaptive triggers: an effect for each, and how game rumble and mods may change them.

import { store } from "../../app/state";
import type { ControllerInfo } from "../../api/types";
import { h } from "../../ui/dom";
import { field, note, section, slider, toggleRow } from "../../ui/fields";
import { triggerEditor } from "./editor";

export async function renderTriggers(el: HTMLElement, info: ControllerInfo): Promise<void> {
  const settings = await store.loadSettings(info.id);
  const t = settings.triggers;
  const edit = (f: () => void) => store.edit(info.id, f);

  el.append(
    note("Эффект применяется сразу — нажмите триггер, чтобы почувствовать. Зоны — это ход триггера от отпущенного (слева) до нажатого до упора (справа)."),
    h(
      "div",
      { class: "two-columns" },
      triggerEditor("Левый триггер (L2)", t.left, (e) => edit(() => (t.left = e))),
      triggerEditor("Правый триггер (R2)", t.right, (e) => edit(() => (t.right = e))),
    ),
    section(
      "Вибрация и моды",
      toggleRow(
        "Триггеры вибрируют вместе с игрой",
        t.rumble_to_triggers,
        (v) => edit(() => (t.rumble_to_triggers = v)),
        "Когда игра включает вибрацию, левый триггер дрожит с большим мотором, правый — с малым. Работает в любой игре с поддержкой Xbox-геймпада.",
      ),
      field("Сила вибрации триггеров", slider({ value: t.rumble_to_triggers_strength, min: 0, max: 100, unit: "%", onInput: (v) => edit(() => (t.rumble_to_triggers_strength = v)) })),
      toggleRow(
        "Разрешить модам менять триггеры и подсветку",
        t.allow_remote,
        (v) => edit(() => (t.allow_remote = v)),
        "Моды для игр (в том числе для DualSenseX) присылают свои эффекты; через минуту без команд контроллер возвращается к настройкам выше.",
      ),
    ),
  );
}
