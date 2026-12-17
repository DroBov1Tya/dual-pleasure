// An Xbox pad drawn as it looks: matte black, offset sticks, the guide button lit at the
// top, and the four face buttons with their coloured letters.

import type { ButtonName } from "../../../api/types";
import { s } from "../../../ui/dom";
import { button, Defs, mirrored, type PadArt, type Seg, stick, stickDefs, svgRoot, trigger, W } from "./kit";

const SHELL: Seg[] = [
  [585, 104, 662, 98, 722, 106],
  [792, 116, 846, 150, 874, 212],
  [906, 286, 936, 396, 942, 466],
  [950, 542, 914, 590, 864, 586],
  [820, 582, 794, 546, 770, 506],
  [744, 466, 704, 442, 640, 442],
  [585, 444, 545, 452, 500, 452],
];

const FACE = { x: 742, y: 232 };
const STEP = 52;
const LETTERS: [ButtonName, string, string, number, number][] = [
  ["NORTH", "Y", "#ffcf3d", 0, -STEP],
  ["EAST", "B", "#ff5361", STEP, 0],
  ["SOUTH", "A", "#4fd06a", 0, STEP],
  ["WEST", "X", "#4aa3ff", -STEP, 0],
];

export function drawXbox(): PadArt {
  const svg = svgRoot("Xbox controller showing the buttons held");
  const defs = new Defs();
  const buttons = new Map<ButtonName, SVGElement>();
  stickDefs(defs);
  const shellFill = defs.radial(
    "shell",
    [
      [0, "#3b3e46"],
      [0.55, "#24262c"],
      [1, "#111215"],
    ],
    0.5,
    0.25,
    0.85,
  );
  const darkPart = defs.linear("dark", [
    [0, "#34373f"],
    [1, "#0f1013"],
  ]);
  const faceFill = defs.radial(
    "face",
    [
      [0, "#3e4149"],
      [1, "#16171b"],
    ],
    0.4,
    0.3,
    0.75,
  );
  const guideFill = defs.radial(
    "guide",
    [
      [0, "#ffffff"],
      [0.6, "#e7e9ee"],
      [1, "#b9bec8"],
    ],
    0.4,
    0.35,
    0.7,
  );
  const shadow = defs.shadow("shadow", 16);
  svg.append(defs.el);

  const lt = trigger(defs, "lt", 262, "LT", darkPart);
  const rt = trigger(defs, "rt", W - 262, "RT", darkPart);
  svg.append(lt.g, rt.g);
  const bumper = (name: ButtonName, flip: boolean) => {
    const d = "M 650 102 C 690 86 762 82 814 98 C 840 106 858 118 868 132 L 854 140 C 824 116 784 106 742 106 C 702 106 676 110 656 114 Z";
    const shape = () => s("path", { d, transform: flip ? `translate(${W} 0) scale(-1 1)` : "" });
    const art = shape();
    art.setAttribute("fill", darkPart);
    return button(buttons, name, shape(), art);
  };
  svg.append(bumper("L1", true), bumper("R1", false));
  svg.append(s("text", { x: 262, y: 112, class: "pad-shoulder-label" }, "LB"), s("text", { x: W - 262, y: 112, class: "pad-shoulder-label" }, "RB"));

  const outline = mirrored(104, SHELL);
  svg.append(
    s("path", { d: outline, fill: "rgba(0,0,0,0.6)", transform: "translate(0 14)", filter: shadow }),
    s("path", { d: outline, fill: shellFill, stroke: "#0a0b0d", "stroke-width": 1.5 }),
    s("path", { d: "M 290 118 C 380 104 620 104 710 118", fill: "none", stroke: "rgba(255,255,255,0.10)", "stroke-width": 3, "stroke-linecap": "round" }),
  );

  // Guide button, lit.
  const guide = { x: 500, y: 150 };
  svg.append(
    s("circle", { cx: guide.x, cy: guide.y, r: 34, fill: "#ffffff", opacity: 0.18, filter: defs.url("soft") }),
    button(
      buttons,
      "HOME",
      s("circle", { cx: guide.x, cy: guide.y, r: 25 }),
      s("circle", { cx: guide.x, cy: guide.y, r: 27, fill: "#0c0d10" }),
      s("circle", { cx: guide.x, cy: guide.y, r: 25, fill: guideFill }),
      s("circle", { cx: guide.x, cy: guide.y, r: 15, fill: "none", stroke: "#3a3d45", "stroke-width": 3 }),
    ),
  );

  // View, Menu and Share.
  const round = (name: ButtonName, x: number, y: number, r: number) => {
    const art = s("circle", { cx: x, cy: y, r, fill: darkPart, stroke: "#08090a", "stroke-width": 1.2 });
    return button(buttons, name, s("circle", { cx: x, cy: y, r }), art);
  };
  svg.append(round("SELECT", 428, 232, 12), round("START", 572, 232, 12));
  svg.append(s("rect", { x: 486, y: 262, width: 28, height: 10, rx: 5, fill: "#16171b", stroke: "#08090a" }));

  // Left stick up top, d-pad below; right stick below, face buttons up top.
  const left = stick(defs, buttons, "L3", 262, 232, "concave");
  const right = stick(defs, buttons, "R3", 618, 352, "concave");
  svg.append(left.well, right.well);

  const dpad = { x: 382, y: 352 };
  svg.append(s("circle", { cx: dpad.x, cy: dpad.y, r: 54, fill: "#0c0d10" }), s("circle", { cx: dpad.x, cy: dpad.y, r: 50, fill: darkPart }));
  const arm = "M -13 -44 Q -13 -48 -9 -48 H 9 Q 13 -48 13 -44 V -14 H -13 Z";
  const dirs: [ButtonName, number][] = [
    ["DPAD_UP", 0],
    ["DPAD_RIGHT", 90],
    ["DPAD_DOWN", 180],
    ["DPAD_LEFT", 270],
  ];
  for (const [name, angle] of dirs) {
    const t = `translate(${dpad.x} ${dpad.y}) rotate(${angle})`;
    svg.append(
      button(
        buttons,
        name,
        s("path", { d: arm, transform: t }),
        s("path", { d: arm, transform: t, fill: "#2c2f36", stroke: "#0b0c0e" }),
        s("path", { d: "M -5 -30 L 5 -30 L 0 -38 Z", transform: t, fill: "#8a909b" }),
      ),
    );
  }
  svg.append(s("rect", { x: dpad.x - 13, y: dpad.y - 14, width: 26, height: 28, fill: "#2c2f36" }));
  svg.append(left.cap, right.cap);

  for (const [name, letter, color, dx, dy] of LETTERS) {
    const x = FACE.x + dx;
    const y = FACE.y + dy;
    svg.append(
      s("circle", { cx: x, cy: y + 3, r: 24, fill: "rgba(0,0,0,0.4)", filter: defs.url("soft") }),
      button(
        buttons,
        name,
        s("circle", { cx: x, cy: y, r: 24 }),
        s("circle", { cx: x, cy: y, r: 24, fill: faceFill, stroke: "#08090a", "stroke-width": 1.2 }),
        s("text", { x, y: y + 8, class: "pad-letter", fill: color }, letter),
      ),
    );
  }

  return {
    svg,
    buttons,
    leftStick: left.cap,
    rightStick: right.cap,
    stickTravel: 16,
    leftTrigger: lt.art,
    rightTrigger: rt.art,
    lightbars: [],
    leds: [],
  };
}
