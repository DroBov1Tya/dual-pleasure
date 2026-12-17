// The lights: the light bar's colour, brightness and motion; and on a DualSense, the player
// LEDs and the mute button's LED.

import { store } from "../../app/state";
import type { ControllerInfo, LightEffect, MicLed, PlayerLedBrightness, PlayerLeds } from "../../api/types";
import { clear, h } from "../../ui/dom";
import { field, section, select, slider, toggleRow } from "../../ui/fields";
import { fromHex, hex } from "../../ui/format";

const PRESETS = ["#4a6cff", "#00c2ff", "#2ee59d", "#ffd23f", "#ff8a3d", "#ff3b5c", "#c04dff", "#ffffff"];

type EffectKind = LightEffect["kind"];
type LedKind = PlayerLeds["kind"];

export async function renderLighting(el: HTMLElement, info: ControllerInfo): Promise<void> {
  const settings = await store.loadSettings(info.id);
  const light = settings.light;
  const edit = (f: () => void) => store.edit(info.id, f);
  const isDualSense = info.kind === "dual_sense" || info.kind === "dual_sense_edge";

  const colorInput = h("input", { type: "color", class: "color-input", value: hex(light.color), "aria-label": "Цвет" });
  const swatches = h(
    "div",
    { class: "swatches" },
    ...PRESETS.map((c) =>
      h("button", {
        type: "button",
        class: "swatch-button",
        style: { background: c },
        "aria-label": `Цвет ${c}`,
        onclick: () => {
          colorInput.value = c;
          edit(() => (light.color = fromHex(c)));
        },
      }),
    ),
  );
  colorInput.addEventListener("input", () => edit(() => (light.color = fromHex(colorInput.value))));

  const period = h("div");
  const drawPeriod = () => {
    clear(period);
    const e = light.effect;
    if (e.kind === "breathing" || e.kind === "rainbow") {
      period.append(
        field(
          "Скорость",
          slider({ value: e.period_ms, min: 500, max: 10000, step: 100, format: (v) => `${(v / 1000).toFixed(1)} с на цикл`, onInput: (v) => edit(() => (e.period_ms = v)) }),
        ),
      );
    }
  };
  const effect = select<EffectKind>(
    light.effect.kind,
    [
      ["static", "Постоянный цвет"],
      ["breathing", "Дыхание"],
      ["rainbow", "Радуга"],
      ["battery", "По заряду"],
      ["off", "Выключена"],
    ],
    (kind) => {
      edit(() => {
        light.effect = kind === "breathing" || kind === "rainbow" ? { kind, period_ms: 3000 } : ({ kind } as LightEffect);
      });
      drawPeriod();
    },
  );
  drawPeriod();

  el.append(
    section(
      "Световая панель",
      h("div", { class: "color-row" }, colorInput, swatches),
      field("Яркость", slider({ value: light.brightness, min: 0, max: 100, unit: "%", onInput: (v) => edit(() => (light.brightness = v)) })),
      field("Режим", effect, "«По заряду» — от зелёного к красному, мигает при заряде ниже 15%."),
      period,
      toggleRow(
        "Цвет задаёт игра",
        light.follow_game,
        (v) => edit(() => (light.follow_game = v)),
        "При эмуляции DualShock 4 игры могут менять цвет сами, как на консоли.",
      ),
    ),
  );

  if (isDualSense) el.append(playerLeds(info.id, light.player_leds, light.player_led_brightness, light.mic_led));
}

function playerLeds(id: string, mode: PlayerLeds, brightness: PlayerLedBrightness, mic: MicLed): HTMLElement {
  const settings = store.settings.get(id)!;
  const light = settings.light;
  const edit = (f: () => void) => store.edit(id, f);

  const custom = h("div", { class: "led-picker" });
  const drawCustom = () => {
    clear(custom);
    if (light.player_leds.kind !== "custom") return;
    const mask = light.player_leds.mask;
    for (let i = 0; i < 5; i++) {
      const on = ((mask >> i) & 1) === 1;
      custom.append(
        h("button", {
          type: "button",
          class: "led-toggle" + (on ? " is-on" : ""),
          "aria-pressed": String(on),
          "aria-label": `Светодиод ${i + 1}`,
          onclick: () => {
            if (light.player_leds.kind === "custom") {
              const next = light.player_leds.mask ^ (1 << i);
              edit(() => (light.player_leds = { kind: "custom", mask: next }));
              drawCustom();
            }
          },
        }),
      );
    }
  };
  drawCustom();

  return section(
    "Индикаторы",
    field(
      "Индикаторы игрока",
      select<LedKind>(
        mode.kind,
        [
          ["player", "Номер игрока"],
          ["battery", "Уровень заряда"],
          ["custom", "Свой узор"],
          ["off", "Выключены"],
        ],
        (kind) => {
          edit(() => (light.player_leds = kind === "custom" ? { kind, mask: 0b00100 } : ({ kind } as PlayerLeds)));
          drawCustom();
        },
      ),
    ),
    custom,
    field(
      "Яркость индикаторов",
      select<PlayerLedBrightness>(
        brightness,
        [
          ["high", "Высокая"],
          ["medium", "Средняя"],
          ["low", "Низкая"],
        ],
        (v) => edit(() => (light.player_led_brightness = v)),
      ),
    ),
    field(
      "Индикатор микрофона",
      select<MicLed>(
        mic,
        [
          ["toggle", "Включается кнопкой mute"],
          ["off", "Не горит"],
          ["on", "Горит"],
          ["pulse", "Мигает"],
        ],
        (v) => edit(() => (light.mic_led = v)),
      ),
    ),
  );
}
