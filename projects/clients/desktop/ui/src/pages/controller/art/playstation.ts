// The PlayStation pads drawn as they look: the DualSense's pearl shell around a black core,
// with its light bar along the touchpad; the DualShock 4 all black, with coloured symbols
// and its light bar along the top.

import type { ButtonName, ControllerKind } from "../../../api/types";
import { s } from "../../../ui/dom";
import { button, Defs, mirrored, type PadArt, type Seg, stick, stickDefs, svgRoot, trigger, W } from "./kit";

const SHELL: Seg[] = [
  [590, 90, 680, 86, 740, 98],
  [805, 110, 852, 148, 878, 212],
  [905, 285, 932, 400, 944, 470],
  [956, 540, 925, 594, 870, 594],
  [826, 594, 798, 560, 774, 515],
  [750, 470, 712, 436, 650, 432],
  [590, 430, 545, 436, 500, 436],
];

const CORE: Seg[] = [
  [570, 236, 640, 236, 668, 240],
  [700, 246, 712, 282, 716, 320],
  [722, 372, 712, 420, 650, 432],
  [590, 430, 545, 436, 500, 436],
];

const DPAD = { x: 236, y: 228 };
const FACE = { x: 764, y: 228 };
const FACE_STEP = 56;

interface Look {
  shell: [number, string][];
  shellEdge: string;
  core: [number, string][] | null;
  pad: [number, string][];
  padEdge: string;
  buttonFill: [number, string][];
  buttonEdge: string;
  arrow: string;
  symbols: Record<"north" | "east" | "south" | "west", string>;
  stick: "concave" | "domed";
}

const DUALSENSE: Look = {
  shell: [
    [0, "#ffffff"],
    [0.55, "#eef0f4"],
    [1, "#c9cdd5"],
  ],
  shellEdge: "#b9bec8",
  core: [
    [0, "#24262c"],
    [1, "#0e0f12"],
  ],
  pad: [
    [0, "#fbfcfd"],
    [1, "#e3e6eb"],
  ],
  padEdge: "#c4c9d2",
  buttonFill: [
    [0, "#ffffff"],
    [0.7, "#e9ebef"],
    [1, "#cfd3da"],
  ],
  buttonEdge: "#aeb3bd",
  arrow: "#8c919c",
  symbols: { north: "#7b818d", east: "#7b818d", south: "#7b818d", west: "#7b818d" },
  stick: "concave",
};

const DUALSHOCK4: Look = {
  shell: [
    [0, "#3a3d45"],
    [0.5, "#24262c"],
    [1, "#121317"],
  ],
  shellEdge: "#0a0b0d",
  core: null,
  pad: [
    [0, "#2b2e35"],
    [1, "#1a1c21"],
  ],
  padEdge: "#0b0c0e",
  buttonFill: [
    [0, "#3c3f47"],
    [1, "#1b1d22"],
  ],
  buttonEdge: "#0d0e10",
  arrow: "#9aa0ab",
  symbols: { north: "#3fc6a6", east: "#ff5b6e", south: "#7aa2ff", west: "#ff80d5" },
  stick: "domed",
};

export function drawPlayStation(kind: ControllerKind): PadArt {
  const isDs4 = kind === "dual_shock4";
  const isEdge = kind === "dual_sense_edge";
  const look = isDs4 ? DUALSHOCK4 : DUALSENSE;
  const svg = svgRoot(`${isDs4 ? "DualShock 4" : isEdge ? "DualSense Edge" : "DualSense"} controller showing the buttons held`);
  const defs = new Defs();
  const buttons = new Map<ButtonName, SVGElement>();
  stickDefs(defs);
  const shellFill = defs.radial("shell", look.shell, 0.5, 0.25, 0.85);
  const padFill = defs.linear("pad", look.pad);
  const buttonFill = defs.radial("btn", look.buttonFill, 0.4, 0.3, 0.75);
  const darkPart = defs.linear("dark", [
    [0, "#33363e"],
    [1, "#101114"],
  ]);
  const shadow = defs.shadow("shadow", 16);
  svg.append(defs.el);

  // Triggers and bumpers sit behind the shell's top edge.
  const l2 = trigger(defs, "l2", 262, "L2", darkPart);
  const r2 = trigger(defs, "r2", W - 262, "R2", darkPart);
  svg.append(l2.g, r2.g);
  const bumper = (name: ButtonName, flip: boolean) => {
    const d = "M 655 94 C 690 79 760 74 812 92 C 838 101 856 114 866 128 L 852 136 C 822 110 782 98 740 98 C 700 98 676 102 660 106 Z";
    const shape = () => s("path", { d, transform: flip ? `translate(${W} 0) scale(-1 1)` : "" });
    const art = shape();
    art.setAttribute("fill", darkPart);
    return button(buttons, name, shape(), art);
  };
  svg.append(bumper("L1", true), bumper("R1", false));
  svg.append(s("text", { x: 262, y: 104, class: "pad-shoulder-label" }, "L1"), s("text", { x: W - 262, y: 104, class: "pad-shoulder-label" }, "R1"));

  if (isEdge) {
    // Back paddles peek out under the grips.
    const paddle = (name: ButtonName, flip: boolean) => {
      const d = "M 820 572 C 840 600 880 612 912 596 L 904 584 C 880 594 850 588 832 566 Z";
      const shape = () => s("path", { d, transform: flip ? `translate(${W} 0) scale(-1 1)` : "" });
      const art = shape();
      art.setAttribute("fill", darkPart);
      return button(buttons, name, shape(), art);
    };
    svg.append(paddle("PADDLE_LEFT", true), paddle("PADDLE_RIGHT", false));
  }

  // The shell, its shadow and its sheen.
  const outline = mirrored(92, SHELL);
  svg.append(
    s("path", { d: outline, fill: "rgba(0,0,0,0.55)", transform: "translate(0 14)", filter: shadow }),
    s("path", { d: outline, fill: shellFill, stroke: look.shellEdge, "stroke-width": 1.5 }),
    s("path", {
      d: "M 300 104 C 380 92 620 92 700 104",
      fill: "none",
      stroke: isDs4 ? "rgba(255,255,255,0.10)" : "rgba(255,255,255,0.9)",
      "stroke-width": 3,
      "stroke-linecap": "round",
    }),
  );
  if (look.core) {
    const coreFill = defs.linear("core", look.core);
    svg.append(s("path", { d: mirrored(236, CORE), fill: coreFill }));
  }

  // Light bar: along the touchpad's sides on a DualSense, across the top on a DualShock 4.
  const lightbars: SVGElement[] = [];
  const glow = (d: string, width: number) => {
    const g = s(
      "g",
      { class: "pad-lightbar" },
      s("path", { d, fill: "none", stroke: "currentColor", "stroke-width": width * 3, "stroke-linecap": "round", opacity: 0.35, filter: defs.url("soft") }),
      s("path", { d, fill: "none", stroke: "currentColor", "stroke-width": width, "stroke-linecap": "round" }),
    );
    lightbars.push(g);
    return g;
  };
  if (isDs4) {
    svg.append(glow("M 372 96 C 440 91 560 91 628 96", 5));
  } else {
    svg.append(glow("M 330 112 C 332 160 335 205 341 238", 4), glow("M 670 112 C 668 160 665 205 659 238", 4));
  }

  // Touchpad.
  const padShape = isDs4
    ? "M 368 108 H 632 Q 648 108 647 124 L 640 222 Q 639 238 623 238 H 377 Q 361 238 360 222 L 353 124 Q 352 108 368 108 Z"
    : "M 348 100 H 652 Q 668 100 667 116 L 658 228 Q 656 246 638 246 H 362 Q 344 246 342 228 L 333 116 Q 332 100 348 100 Z";
  const touchArt = s("path", { d: padShape, fill: padFill, stroke: look.padEdge, "stroke-width": 1.5 });
  const touchLayer = s("g", {});
  svg.append(
    button(buttons, "TOUCHPAD", s("path", { d: padShape }), touchArt, s("path", { d: isDs4 ? "M 372 116 H 628" : "M 352 108 H 648", stroke: "rgba(255,255,255,0.35)", "stroke-width": 2 })),
    touchLayer,
  );
  const touch = isDs4
    ? { x: 360, y: 108, w: 280, h: 130, maxX: 1919, maxY: 942, layer: touchLayer }
    : { x: 340, y: 100, w: 320, h: 146, maxX: 1919, maxY: 1079, layer: touchLayer };

  // Create / Share and Options.
  const small = (name: ButtonName, x: number, angle: number) => {
    const shape = () => s("rect", { x: x - 6, y: 112, width: 12, height: 30, rx: 6, transform: `rotate(${angle} ${x} 127)` });
    const art = shape();
    art.setAttribute("fill", isDs4 ? "#2c2f36" : "#1c1e23");
    return button(buttons, name, shape(), art);
  };
  svg.append(small("SELECT", isDs4 ? 335 : 312, -18), small("START", isDs4 ? 665 : 688, 18));

  // D-pad: four separate arrows pointing in.
  const arrowShape = "M -17 -60 Q -17 -66 -11 -66 H 11 Q 17 -66 17 -60 V -28 L 0 -11 L -17 -28 Z";
  const dirs: [ButtonName, number][] = [
    ["DPAD_UP", 0],
    ["DPAD_RIGHT", 90],
    ["DPAD_DOWN", 180],
    ["DPAD_LEFT", 270],
  ];
  for (const [name, angle] of dirs) {
    const t = `translate(${DPAD.x} ${DPAD.y}) rotate(${angle})`;
    svg.append(
      s("path", { d: arrowShape, transform: `${t} translate(0 3)`, fill: "rgba(0,0,0,0.25)", filter: defs.url("soft") }),
      button(
        buttons,
        name,
        s("path", { d: arrowShape, transform: t }),
        s("path", { d: arrowShape, transform: t, fill: buttonFill, stroke: look.buttonEdge, "stroke-width": 1.2 }),
        s("path", { d: "M -6 -40 L 6 -40 L 0 -50 Z", transform: t, fill: look.arrow }),
      ),
    );
  }

  // Face buttons with their symbols.
  const face = (name: ButtonName, x: number, y: number, symbol: SVGElement) => {
    svg.append(
      s("circle", { cx: x, cy: y + 3, r: 26, fill: "rgba(0,0,0,0.25)", filter: defs.url("soft") }),
      button(buttons, name, s("circle", { cx: x, cy: y, r: 26 }), s("circle", { cx: x, cy: y, r: 26, fill: buttonFill, stroke: look.buttonEdge, "stroke-width": 1.2 }), symbol),
    );
  };
  const sym = (color: string) => ({ fill: "none", stroke: color, "stroke-width": 3, "stroke-linejoin": "round", "stroke-linecap": "round" });
  const n = { x: FACE.x, y: FACE.y - FACE_STEP };
  const e = { x: FACE.x + FACE_STEP, y: FACE.y };
  const so = { x: FACE.x, y: FACE.y + FACE_STEP };
  const w = { x: FACE.x - FACE_STEP, y: FACE.y };
  face("NORTH", n.x, n.y, s("path", { d: `M ${n.x} ${n.y - 12} L ${n.x + 12} ${n.y + 9} L ${n.x - 12} ${n.y + 9} Z`, ...sym(look.symbols.north) }));
  face("EAST", e.x, e.y, s("circle", { cx: e.x, cy: e.y, r: 11, ...sym(look.symbols.east) }));
  face("SOUTH", so.x, so.y, s("path", { d: `M ${so.x - 10} ${so.y - 10} L ${so.x + 10} ${so.y + 10} M ${so.x + 10} ${so.y - 10} L ${so.x - 10} ${so.y + 10}`, ...sym(look.symbols.south) }));
  face("WEST", w.x, w.y, s("rect", { x: w.x - 10, y: w.y - 10, width: 20, height: 20, ...sym(look.symbols.west) }));

  // Sticks.
  const left = stick(defs, buttons, "L3", 392, 340, look.stick);
  const right = stick(defs, buttons, "R3", 608, 340, look.stick);
  svg.append(left.well, right.well, left.cap, right.cap);

  // Home, mute, speaker and player LEDs.
  const home = { x: 500, y: 344 };
  svg.append(
    button(
      buttons,
      "HOME",
      s("circle", { cx: home.x, cy: home.y, r: 17 }),
      s("circle", { cx: home.x, cy: home.y, r: 17, fill: darkPart, stroke: "#050506", "stroke-width": 1.5 }),
      s("ellipse", { cx: home.x - 4, cy: home.y - 6, rx: 8, ry: 4, fill: "rgba(255,255,255,0.18)" }),
    ),
  );
  let mic: SVGElement | undefined;
  if (!isDs4) {
    const muteShape = () => s("rect", { x: 482, y: 380, width: 36, height: 10, rx: 5 });
    const muteArt = muteShape();
    muteArt.setAttribute("class", "pad-mic");
    mic = muteArt;
    svg.append(button(buttons, "MUTE", muteShape(), muteArt));
  }
  const speaker = s("g", { fill: isDs4 ? "#0b0c0e" : "#2b2e35" });
  const speakerY = isDs4 ? 262 : 402;
  for (let row = 0; row < 3; row++) {
    for (let col = -4; col <= 4; col++) {
      speaker.append(s("circle", { cx: 500 + col * 8 + (row % 2) * 4, cy: speakerY + row * 7, r: 1.6 }));
    }
  }
  svg.append(speaker);

  const leds: SVGElement[] = [];
  if (!isDs4) {
    for (let i = 0; i < 5; i++) {
      const led = s("rect", { x: 500 + (i - 2) * 15 - 5, y: 256, width: 10, height: 3, rx: 1.5, class: "pad-led" });
      leds.push(led);
      svg.append(led);
    }
  }

  if (isEdge) {
    const fn = (name: ButtonName, x: number) => {
      const shape = () => s("rect", { x: x - 12, y: 414, width: 24, height: 9, rx: 4.5 });
      const art = shape();
      art.setAttribute("fill", "#2a2d33");
      return button(buttons, name, shape(), art);
    };
    svg.append(fn("FN_LEFT", 440), fn("FN_RIGHT", 560));
  }

  return {
    svg,
    buttons,
    leftStick: left.cap,
    rightStick: right.cap,
    stickTravel: 16,
    leftTrigger: l2.art,
    rightTrigger: r2.art,
    touch,
    lightbars,
    leds,
    mic,
  };
}
