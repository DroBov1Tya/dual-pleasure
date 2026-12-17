// The pad as it looks, lit from each telemetry frame: held buttons glow in the accent,
// sticks move, triggers fill, touches appear on the touchpad, and the light bar, player
// LEDs and mute LED show what the pad was told.

import { Button, type ControllerKind, type Telemetry } from "../../api/types";
import { s } from "../../ui/dom";
import type { PadArt } from "./art/kit";
import { drawPlayStation } from "./art/playstation";
import { drawXbox } from "./art/xbox";

export interface PadView {
  svg: SVGSVGElement;
  update(t: Telemetry): void;
}

export function buildPad(kind: ControllerKind): PadView {
  // A gamepad we do not know is drawn as the most common shape.
  const art: PadArt = kind === "xbox" || kind === "generic" ? drawXbox() : drawPlayStation(kind);
  const dots = art.touch ? [0, 1].map(() => s("circle", { r: 11, class: "pad-touch" })) : [];
  if (art.touch) art.touch.layer.append(...dots);

  return {
    svg: art.svg,
    update(t) {
      const held = t.input.buttons;
      for (const [name, el] of art.buttons) el.classList.toggle("is-on", (held & Button[name]) !== 0);

      const move = (g: SVGGElement, x: number, y: number) => {
        const k = art.stickTravel / 127.5;
        g.setAttribute("transform", `translate(${((x - 127.5) * k).toFixed(1)} ${((y - 127.5) * k).toFixed(1)})`);
      };
      move(art.leftStick, t.input.left_stick.x, t.input.left_stick.y);
      move(art.rightStick, t.input.right_stick.x, t.input.right_stick.y);

      for (const [trigger, value] of [
        [art.leftTrigger, t.input.left_trigger],
        [art.rightTrigger, t.input.right_trigger],
      ] as const) {
        const h = (trigger.height * value) / 255;
        trigger.fill.setAttribute("y", String(trigger.top + trigger.height - h));
        trigger.fill.setAttribute("height", String(h));
      }

      if (art.touch) {
        const area = art.touch;
        dots.forEach((dot, i) => {
          const p = t.input.touch[i];
          dot.style.display = p.active ? "" : "none";
          if (p.active) {
            dot.setAttribute("cx", String(area.x + (Math.min(p.x, area.maxX) / area.maxX) * area.w));
            dot.setAttribute("cy", String(area.y + (Math.min(p.y, area.maxY) / area.maxY) * area.h));
          }
        });
      }

      const c = t.feedback.light;
      const lit = c.r + c.g + c.b > 0;
      for (const bar of art.lightbars) {
        bar.style.color = lit ? `rgb(${c.r} ${c.g} ${c.b})` : "#3a3f4b";
      }
      art.leds.forEach((led, i) => led.classList.toggle("is-on", ((t.feedback.player_leds >> i) & 1) === 1));
      art.mic?.classList.toggle("is-lit", t.feedback.mic_led);
    },
  };
}
