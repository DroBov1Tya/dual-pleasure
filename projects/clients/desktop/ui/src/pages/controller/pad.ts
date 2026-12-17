// A schematic of the pad, drawn once and lit from each telemetry frame: buttons glow in the
// accent while held, sticks move, triggers fill, touches appear on the touchpad, and the
// light bar and player LEDs show what the pad was told.

import { Button, type ButtonName, type ControllerKind, type Telemetry } from "../../api/types";
import { s } from "../../ui/dom";

const BODY =
  "M200 110 C262 94 538 94 600 110 C690 126 742 186 762 300 C782 410 744 462 692 458 C642 454 612 394 572 352 L228 352 C188 394 158 454 108 458 C56 462 18 410 38 300 C58 186 110 126 200 110 Z";

interface Glyphs {
  north: string;
  east: string;
  south: string;
  west: string;
}

const PLAYSTATION: Glyphs = { north: "△", east: "○", south: "✕", west: "□" };
const XBOX: Glyphs = { north: "Y", east: "B", south: "A", west: "X" };

export interface PadView {
  svg: SVGSVGElement;
  update(t: Telemetry): void;
}

export function buildPad(kind: ControllerKind): PadView {
  const isXbox = kind === "xbox";
  const isEdge = kind === "dual_sense_edge";
  const hasLeds = kind === "dual_sense" || kind === "dual_sense_edge";
  const glyphs = isXbox ? XBOX : PLAYSTATION;
  const buttons = new Map<ButtonName, SVGElement>();
  const mark = <T extends SVGElement>(name: ButtonName, el: T): T => {
    el.classList.add("pad-button");
    buttons.set(name, el);
    return el;
  };

  const svg = s("svg", { viewBox: "0 0 800 480", class: "pad-svg", role: "img", "aria-label": "Схема контроллера с нажатыми кнопками" });

  // Triggers fill from the bottom as they are pulled.
  const triggerFill = (x: number) => {
    const clip = `clip-${x}`;
    const defs = s("defs", {}, s("clipPath", { id: clip }, s("rect", { x, y: 14, width: 96, height: 40, rx: 10 })));
    const fill = s("rect", { x, y: 54, width: 96, height: 0, class: "pad-trigger-fill", "clip-path": `url(#${clip})` });
    svg.append(defs, s("rect", { x, y: 14, width: 96, height: 40, rx: 10, class: "pad-part" }), fill);
    return fill;
  };
  const l2 = triggerFill(146);
  const r2 = triggerFill(558);
  const l2Label = s("text", { x: 194, y: 40, class: "pad-label" }, isXbox ? "LT" : "L2");
  const r2Label = s("text", { x: 606, y: 40, class: "pad-label" }, isXbox ? "RT" : "R2");
  svg.append(l2Label, r2Label);
  svg.append(
    mark("L1", s("rect", { x: 138, y: 64, width: 112, height: 22, rx: 11 })),
    mark("R1", s("rect", { x: 550, y: 64, width: 112, height: 22, rx: 11 })),
    s("text", { x: 194, y: 80, class: "pad-label pad-label-small" }, isXbox ? "LB" : "L1"),
    s("text", { x: 606, y: 80, class: "pad-label pad-label-small" }, isXbox ? "RB" : "R1"),
  );

  svg.append(s("path", { d: BODY, class: "pad-body" }));

  // Touchpad (PlayStation) and its light bar on both sides.
  const lightbar: SVGElement[] = [];
  const touches: SVGCircleElement[] = [];
  if (!isXbox) {
    svg.append(mark("TOUCHPAD", s("rect", { x: 292, y: 112, width: 216, height: 118, rx: 16 })));
    for (const x of [284, 516]) {
      const bar = s("rect", { x: x - 3, y: 124, width: 6, height: 94, rx: 3, class: "pad-lightbar" });
      lightbar.push(bar);
      svg.append(bar);
    }
    for (let i = 0; i < 2; i++) {
      const dot = s("circle", { r: 9, cx: 0, cy: 0, class: "pad-touch" });
      touches.push(dot);
      svg.append(dot);
    }
  } else {
    const bar = s("rect", { x: 360, y: 118, width: 80, height: 6, rx: 3, class: "pad-lightbar" });
    lightbar.push(bar);
    svg.append(bar);
  }

  // Player LEDs under the touchpad.
  const leds: SVGCircleElement[] = [];
  if (hasLeds) {
    for (let i = 0; i < 5; i++) {
      const led = s("circle", { cx: 376 + i * 12, cy: 244, r: 3.5, class: "pad-led" });
      leds.push(led);
      svg.append(led);
    }
  }

  // D-pad.
  const dx = 190;
  const dy = 210;
  svg.append(
    mark("DPAD_UP", s("path", { d: `M${dx - 13} ${dy - 50} h26 v30 l-13 12 l-13 -12 z` })),
    mark("DPAD_DOWN", s("path", { d: `M${dx - 13} ${dy + 50} h26 v-30 l-13 -12 l-13 12 z` })),
    mark("DPAD_LEFT", s("path", { d: `M${dx - 50} ${dy - 13} v26 h30 l12 -13 l-12 -13 z` })),
    mark("DPAD_RIGHT", s("path", { d: `M${dx + 50} ${dy - 13} v26 h-30 l-12 -13 l12 -13 z` })),
  );

  // Face buttons.
  const fx = 610;
  const fy = 210;
  const face = (name: ButtonName, x: number, y: number, glyph: string) => {
    svg.append(mark(name, s("circle", { cx: x, cy: y, r: 19 })), s("text", { x, y: y + 6, class: "pad-glyph" }, glyph));
  };
  face("NORTH", fx, fy - 38, glyphs.north);
  face("EAST", fx + 38, fy, glyphs.east);
  face("SOUTH", fx, fy + 38, glyphs.south);
  face("WEST", fx - 38, fy, glyphs.west);

  // Small buttons.
  svg.append(
    mark("SELECT", s("rect", { x: 254, y: 128, width: 18, height: 30, rx: 9 })),
    mark("START", s("rect", { x: 528, y: 128, width: 18, height: 30, rx: 9 })),
    mark("HOME", s("circle", { cx: 400, cy: 292, r: 15 })),
  );
  if (!isXbox) svg.append(mark("MUTE", s("rect", { x: 388, y: 318, width: 24, height: 10, rx: 5 })));

  // Sticks: a well, and a cap that moves and lights when clicked.
  const stick = (name: ButtonName, cx: number, cy: number) => {
    svg.append(s("circle", { cx, cy, r: 44, class: "pad-well" }));
    const cap = mark(name, s("circle", { cx, cy, r: 27 }));
    svg.append(cap);
    return cap as SVGCircleElement;
  };
  const leftStick = isXbox ? stick("L3", 190, 300) : stick("L3", 300, 300);
  const rightStick = stick("R3", 500, 300);
  if (isXbox) {
    // Xbox: the left stick sits up top and the d-pad below.
    leftStick.setAttribute("cy", "200");
    svg.querySelectorAll(".pad-well")[0]?.setAttribute("cy", "200");
    for (const name of ["DPAD_UP", "DPAD_DOWN", "DPAD_LEFT", "DPAD_RIGHT"] as ButtonName[]) {
      buttons.get(name)?.setAttribute("transform", "translate(110 90)");
    }
  }

  if (isEdge) {
    svg.append(
      mark("FN_LEFT", s("rect", { x: 312, y: 358, width: 26, height: 12, rx: 6 })),
      mark("FN_RIGHT", s("rect", { x: 462, y: 358, width: 26, height: 12, rx: 6 })),
      mark("PADDLE_LEFT", s("path", { d: "M150 420 q30 -30 60 -20 l-8 20 q-22 -6 -44 12 z" })),
      mark("PADDLE_RIGHT", s("path", { d: "M650 420 q-30 -30 -60 -20 l8 20 q22 -6 44 12 z" })),
    );
  }

  return {
    svg,
    update(t) {
      const pressed = t.input.buttons;
      for (const [name, el] of buttons) el.classList.toggle("is-on", (pressed & Button[name]) !== 0);
      const place = (cap: SVGCircleElement, x: number, y: number) => {
        cap.setAttribute("transform", `translate(${((x - 127.5) / 127.5) * 18} ${((y - 127.5) / 127.5) * 18})`);
      };
      place(leftStick, t.input.left_stick.x, t.input.left_stick.y);
      place(rightStick, t.input.right_stick.x, t.input.right_stick.y);
      for (const [fill, value] of [
        [l2, t.input.left_trigger],
        [r2, t.input.right_trigger],
      ] as const) {
        const h = (40 * value) / 255;
        fill.setAttribute("y", String(54 - h));
        fill.setAttribute("height", String(h));
      }
      touches.forEach((dot, i) => {
        const p = t.input.touch[i];
        dot.style.display = p.active ? "" : "none";
        if (p.active) {
          dot.setAttribute("cx", String(292 + (p.x / 1919) * 216));
          dot.setAttribute("cy", String(112 + (Math.min(p.y, 1079) / 1079) * 118));
        }
      });
      const c = t.feedback.light;
      for (const bar of lightbar) bar.style.fill = `rgb(${c.r} ${c.g} ${c.b})`;
      leds.forEach((led, i) => led.classList.toggle("is-on", (t.feedback.player_leds >> i) & 1 ? true : false));
      buttons.get("MUTE")?.classList.toggle("is-lit", t.feedback.mic_led);
    },
  };
}
