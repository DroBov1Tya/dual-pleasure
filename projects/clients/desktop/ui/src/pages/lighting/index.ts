// The lights: the light bar's colour, brightness and motion; and on a DualSense, the player
// LEDs and the mute button's LED.

import { buildPad } from "../controller/pad";
import { store } from "../../app/state";
import type { ControllerInfo, LightEffect, MicLed, PlayerLedBrightness, PlayerLeds } from "../../api/types";
import { clear, h } from "../../ui/dom";
import { field, section, select, slider, toggleRow } from "../../ui/fields";
import { fromHex, hex } from "../../ui/format";

const PRESETS = ["#4a6cff", "#00c2ff", "#2ee59d", "#ffd23f", "#ff8a3d", "#ff3b5c", "#c04dff", "#ffffff"];

type EffectKind = LightEffect["kind"];
type LedKind = PlayerLeds["kind"];

export async function renderLighting(el: HTMLElement, info: ControllerInfo): Promise<() => void> {
  const settings = await store.loadSettings(info.id);
  const light = settings.light;
  const edit = (f: () => void) => store.edit(info.id, f);
  const isDualSense = info.kind === "dual_sense" || info.kind === "dual_sense_edge";

  const colorInput = h("input", { type: "color", class: "color-input", value: hex(light.color), "aria-label": "Colour" });
  const swatches = h(
    "div",
    { class: "swatches" },
    ...PRESETS.map((c) =>
      h("button", {
        type: "button",
        class: "swatch-button",
        style: { background: c },
        "aria-label": `Colour ${c}`,
        onclick: () => {
          colorInput.value = c;
          edit(() => (light.color = fromHex(c)));
          markSwatches();
        },
      }),
    ),
  );
  // The swatch of the colour in use wears a ring.
  const markSwatches = () => {
    [...swatches.children].forEach((b, i) => b.setAttribute("aria-pressed", String(PRESETS[i] === colorInput.value.toLowerCase())));
  };
  markSwatches();
  colorInput.addEventListener("input", () => {
    edit(() => (light.color = fromHex(colorInput.value)));
    markSwatches();
  });

  const period = h("div");
  const drawPeriod = () => {
    clear(period);
    const e = light.effect;
    if (e.kind === "breathing" || e.kind === "rainbow") {
      period.append(
        field(
          "Speed",
          slider({ value: e.period_ms, min: 500, max: 10000, step: 100, format: (v) => `${(v / 1000).toFixed(1)} s per cycle`, onInput: (v) => edit(() => (e.period_ms = v)) }),
        ),
      );
    }
  };
  const effect = select<EffectKind>(
    light.effect.kind,
    [
      ["static", "Steady"],
      ["breathing", "Breathing"],
      ["rainbow", "Rainbow"],
      ["battery", "Battery level"],
      ["off", "Off"],
    ],
    (kind) => {
      edit(() => {
        light.effect = kind === "breathing" || kind === "rainbow" ? { kind, period_ms: 3000 } : ({ kind } as LightEffect);
      });
      drawPeriod();
    },
  );
  drawPeriod();

  const columns = h("div", { class: "column" });
  const preview = buildPad(info.kind);
  const color = h("code", null, hex(light.color));
  const stage = h("div", { class: "stage lighting-preview" },
    h("div", { class: "stage-pad" }, preview.el),
    h("div", { class: "light-output" }, "Live light bar", color));
  el.append(h("div", { class: "two-columns" }, stage, columns));
  columns.append(
    section(
      "Light bar",
      h("div", { class: "color-row" }, h("span", { class: "color-well" }, colorInput), swatches),
      field("Brightness", slider({ value: light.brightness, min: 0, max: 100, unit: "%", onInput: (v) => edit(() => (light.brightness = v)) })),
      field("Effect", effect, "Battery level goes from green to red and blinks below 15%."),
      period,
      toggleRow(
        "Let the game set the colour",
        light.follow_game,
        (v) => edit(() => (light.follow_game = v)),
        "With DualShock 4 emulation, games can change the colour themselves, as on a console.",
      ),
    ),
  );

  if (isDualSense) columns.append(playerLeds(info.id, light.player_leds, light.player_led_brightness, light.mic_led));
  return store.onTelemetry(({ feedback }) => {
    preview.updateLights(feedback);
    color.textContent = hex(feedback.light).toUpperCase();
    color.style.borderColor = hex(feedback.light);
  });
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
          "aria-label": `Light ${i + 1}`,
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
    "Indicators",
    field(
      "Player lights",
      select<LedKind>(
        mode.kind,
        [
          ["player", "Player number"],
          ["battery", "Battery level"],
          ["custom", "Custom pattern"],
          ["off", "Off"],
        ],
        (kind) => {
          edit(() => (light.player_leds = kind === "custom" ? { kind, mask: 0b00100 } : ({ kind } as PlayerLeds)));
          drawCustom();
        },
      ),
    ),
    custom,
    field(
      "Player light brightness",
      select<PlayerLedBrightness>(
        brightness,
        [
          ["high", "High"],
          ["medium", "Medium"],
          ["low", "Low"],
        ],
        (v) => edit(() => (light.player_led_brightness = v)),
      ),
    ),
    field(
      "Mute light",
      select<MicLed>(
        mic,
        [
          ["toggle", "Toggled by the mute button"],
          ["off", "Off"],
          ["on", "On"],
          ["pulse", "Blinking"],
        ],
        (v) => edit(() => (light.mic_led = v)),
      ),
    ),
  );
}
