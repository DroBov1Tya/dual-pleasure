// Drawing tools shared by the pad illustrations: symmetric outlines, gradients with ids
// unique to one drawing, and buttons that glow in the accent when held.

import type { ButtonName } from "../../../api/types";
import { s } from "../../../ui/dom";

export const W = 1000;
export const H = 620;

/** A cubic segment: two control points, then the end point. */
export type Seg = [number, number, number, number, number, number];

const mx = (x: number) => W - x;

/**
 * A closed outline symmetric about the vertical centre: the right half is given from a point
 * on the axis at the top, clockwise, to a point on the axis at the bottom; the left half is
 * its mirror image.
 */
export function mirrored(startY: number, right: Seg[]): string {
  const points: [number, number][] = [[W / 2, startY]];
  let d = `M ${W / 2} ${startY}`;
  for (const [c1x, c1y, c2x, c2y, x, y] of right) {
    d += ` C ${c1x} ${c1y} ${c2x} ${c2y} ${x} ${y}`;
    points.push([x, y]);
  }
  for (let i = right.length - 1; i >= 0; i--) {
    const [c1x, c1y, c2x, c2y] = right[i];
    const [px, py] = points[i];
    d += ` C ${mx(c2x)} ${c2y} ${mx(c1x)} ${c1y} ${mx(px)} ${py}`;
  }
  return d + " Z";
}

/** One drawing's <defs>, with ids that cannot clash with another drawing's. */
export class Defs {
  readonly el = s("defs");
  private readonly prefix = `pad${Math.random().toString(36).slice(2, 8)}`;

  id(name: string): string {
    return `${this.prefix}-${name}`;
  }

  url(name: string): string {
    return `url(#${this.id(name)})`;
  }

  linear(name: string, stops: [number, string][], x1 = 0, y1 = 0, x2 = 0, y2 = 1): string {
    this.el.append(
      s(
        "linearGradient",
        { id: this.id(name), x1, y1, x2, y2 },
        ...stops.map(([o, c]) => s("stop", { offset: o, "stop-color": c })),
      ),
    );
    return this.url(name);
  }

  radial(name: string, stops: [number, string][], cx = 0.5, cy = 0.5, r = 0.5, fx = cx, fy = cy): string {
    this.el.append(
      s(
        "radialGradient",
        { id: this.id(name), cx, cy, r, fx, fy },
        ...stops.map(([o, c]) => s("stop", { offset: o, "stop-color": c })),
      ),
    );
    return this.url(name);
  }

  /** A soft drop shadow under the whole pad. */
  shadow(name: string, blur: number): string {
    this.el.append(s("filter", { id: this.id(name), x: -0.2, y: -0.2, width: 1.4, height: 1.4 }, s("feGaussianBlur", { stdDeviation: blur })));
    return this.url(name);
  }

  clip(name: string, shape: SVGElement): string {
    this.el.append(s("clipPath", { id: this.id(name) }, shape));
    return this.url(name);
  }
}

/** What an illustration hands to the live view. */
export interface PadArt {
  svg: SVGSVGElement;
  buttons: Map<ButtonName, SVGElement>;
  /** Groups that move with the sticks; their resting place is the origin. */
  leftStick: SVGGElement;
  rightStick: SVGGElement;
  /** How far a stick cap travels at full tilt. */
  stickTravel: number;
  leftTrigger: TriggerArt;
  rightTrigger: TriggerArt;
  /** The touchpad's surface in drawing units, and the pad's own touch range. */
  touch?: { x: number; y: number; w: number; h: number; maxX: number; maxY: number; layer: SVGGElement };
  /** Elements whose `color` takes the light bar colour (they draw with currentColor). */
  lightbars: SVGElement[];
  leds: SVGElement[];
  mic?: SVGElement;
}

export interface TriggerArt {
  fill: SVGRectElement;
  top: number;
  height: number;
}

/**
 * A button: its drawing, plus a copy of its outline that lights up in the accent while the
 * button is held.
 */
export function button(
  buttons: Map<ButtonName, SVGElement>,
  name: ButtonName,
  press: SVGElement,
  ...art: SVGElement[]
): SVGGElement {
  press.setAttribute("class", "pad-press");
  const g = s("g", { class: "pad-button" }, ...art, press);
  buttons.set(name, g);
  return g;
}

/** A trigger seen from above, filling with the accent as it is pulled. */
export function trigger(defs: Defs, name: string, cx: number, label: string, body: string): { g: SVGGElement; art: TriggerArt } {
  const top = 14;
  const height = 62;
  const shape = `M ${cx - 78} ${top + height} C ${cx - 74} ${top + 18} ${cx - 44} ${top} ${cx} ${top} C ${cx + 44} ${top} ${cx + 74} ${top + 18} ${cx + 78} ${top + height} Z`;
  const clip = defs.clip(`${name}-clip`, s("path", { d: shape }));
  const fill = s("rect", { x: cx - 80, y: top + height, width: 160, height: 0, class: "pad-trigger-fill", "clip-path": clip });
  const g = s(
    "g",
    {},
    s("path", { d: shape, fill: body }),
    fill,
    s("path", { d: `M ${cx - 60} ${top + 22} C ${cx - 30} ${top + 8} ${cx + 30} ${top + 8} ${cx + 60} ${top + 22}`, fill: "none", stroke: "rgba(255,255,255,0.18)", "stroke-width": 2, "stroke-linecap": "round" }),
    s("text", { x: cx, y: top + 46, class: "pad-trigger-label" }, label),
  );
  return { g, art: { fill, top, height } };
}

/** A stick: a dark well, and a cap that moves (the returned group) and lights when clicked. */
export function stick(
  defs: Defs,
  buttons: Map<ButtonName, SVGElement>,
  name: "L3" | "R3",
  cx: number,
  cy: number,
  style: "concave" | "domed",
): { well: SVGGElement; cap: SVGGElement } {
  const well = s(
    "g",
    {},
    s("circle", { cx, cy, r: 60, fill: defs.url("well") }),
    s("circle", { cx, cy, r: 60, fill: "none", stroke: "rgba(255,255,255,0.06)", "stroke-width": 1.5 }),
  );
  const parts: SVGElement[] = [
    s("circle", { cx, cy: cy + 4, r: 46, fill: "rgba(0,0,0,0.55)", filter: defs.url("soft") }),
    s("circle", { cx, cy, r: 46, fill: defs.url("cap") }),
    s("circle", { cx, cy, r: 41, fill: "none", stroke: "#2c2f36", "stroke-width": 5, "stroke-dasharray": "2.2 2.6" }),
  ];
  if (style === "concave") {
    parts.push(
      s("circle", { cx, cy, r: 33, fill: defs.url("concave") }),
      s("path", { d: `M ${cx - 26} ${cy + 14} A 30 30 0 0 0 ${cx + 26} ${cy + 14}`, fill: "none", stroke: "rgba(255,255,255,0.10)", "stroke-width": 2 }),
    );
  } else {
    parts.push(
      s("circle", { cx, cy, r: 33, fill: defs.url("dome") }),
      s("ellipse", { cx: cx - 8, cy: cy - 12, rx: 14, ry: 8, fill: "rgba(255,255,255,0.10)" }),
    );
  }
  const press = s("circle", { cx, cy, r: 46 });
  const cap = s("g", {}, button(buttons, name, press, ...parts));
  return { well, cap };
}

/** Gradients every pad uses for its sticks. */
export function stickDefs(defs: Defs): void {
  defs.radial("well", [
    [0, "#050608"],
    [0.85, "#0d0f13"],
    [1, "#1b1d22"],
  ]);
  defs.radial(
    "cap",
    [
      [0, "#4b4f58"],
      [0.7, "#24272d"],
      [1, "#15161a"],
    ],
    0.4,
    0.35,
    0.7,
  );
  defs.radial(
    "concave",
    [
      [0, "#1a1c21"],
      [0.75, "#2a2d34"],
      [1, "#3d414a"],
    ],
    0.5,
    0.6,
    0.55,
  );
  defs.radial(
    "dome",
    [
      [0, "#40444d"],
      [1, "#1d1f24"],
    ],
    0.4,
    0.35,
    0.7,
  );
  defs.el.append(s("filter", { id: defs.id("soft"), x: -0.3, y: -0.3, width: 1.6, height: 1.6 }, s("feGaussianBlur", { stdDeviation: 3 })));
}

export function svgRoot(label: string): SVGSVGElement {
  return s("svg", { viewBox: `0 0 ${W} ${H}`, class: "pad-svg", role: "img", "aria-label": label });
}
