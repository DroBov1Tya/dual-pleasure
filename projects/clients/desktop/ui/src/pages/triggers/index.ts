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
    note("Effects apply at once: pull the trigger to feel them. Zones run along the trigger's travel, from released (left) to fully pulled (right)."),
    h(
      "div",
      { class: "two-columns" },
      triggerEditor("Left trigger (L2)", t.left, (e) => edit(() => (t.left = e))),
      triggerEditor("Right trigger (R2)", t.right, (e) => edit(() => (t.right = e))),
    ),
    section(
      "Rumble and mods",
      toggleRow(
        "Triggers rumble with the game",
        t.rumble_to_triggers,
        (v) => edit(() => (t.rumble_to_triggers = v)),
        "When the game rumbles, the left trigger buzzes with the large motor and the right one with the small motor. Works in any game that supports an Xbox controller.",
      ),
      field("Trigger rumble strength", slider({ value: t.rumble_to_triggers_strength, min: 0, max: 100, unit: "%", onInput: (v) => edit(() => (t.rumble_to_triggers_strength = v)) })),
      toggleRow(
        "Let mods change the triggers and lights",
        t.allow_remote,
        (v) => edit(() => (t.allow_remote = v)),
        "Game mods, including those made for DualSenseX, send their own effects. A minute after the last command, the controller returns to the settings above.",
      ),
    ),
  );
}
