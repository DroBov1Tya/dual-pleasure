import { Button, type ButtonName, type ControllerKind, type Telemetry } from "../../api/types";
import { controllerImage } from "../../ui/controller";
import { h } from "../../ui/dom";
import { kindName } from "../../ui/format";

// Centres and sizes measured on the 480 × 320 previews. All layers scale with the photo.
export function buildPad(kind: ControllerKind) {
  const xbox = kind === "xbox" || kind === "generic";
  const ds4 = kind === "dual_shock4";
  const edge = kind === "dual_sense_edge";
  const photo = controllerImage(kind, 480, kindName[kind]);
  const el = h("div", { class: "pad-photo" }, photo);
  const buttons = new Map<ButtonName, HTMLElement>();

  function layer(cls: string, x: number, y: number, w: number, height = w) {
    const node = h("span", { class: cls, style: {
      left: `${(x - w / 2) / 4.8}%`, top: `${(y - height / 2) / 3.2}%`,
      width: `${w / 4.8}%`, height: `${height / 3.2}%`,
    } });
    el.append(node);
    return node;
  }

  function button(name: ButtonName, x: number, y: number, w: number, height = w) {
    const node = layer("pad-press", x, y, w, height);
    buttons.set(name, node);
    return node;
  }

  function diamond(names: ButtonName[], x: number, y: number, offset: number, size: number) {
    button(names[0], x, y - offset, size);
    button(names[1], x + offset, y, size);
    button(names[2], x, y + offset, size);
    button(names[3], x - offset, y, size);
  }

  const dpad: ButtonName[] = ["DPAD_UP", "DPAD_RIGHT", "DPAD_DOWN", "DPAD_LEFT"];
  const face: ButtonName[] = ["NORTH", "EAST", "SOUTH", "WEST"];
  if (xbox) {
    diamond(dpad, 177, 172, 25, 25);
    diamond(face, 366, 94, 32, 34);
    button("HOME", 240, 47, 39);
    button("SELECT", 205, 93, 22);
    button("START", 275, 93, 22);
  } else {
    diamond(dpad, ds4 ? 85 : 89, ds4 ? 103 : edge ? 93 : 96, 25, 29);
    diamond(face, ds4 ? 397 : 392, ds4 ? 102 : edge ? 93 : 96, ds4 ? 36 : 35, 33);
    button("HOME", 240, ds4 ? 174 : 159, 32);
    button("SELECT", ds4 ? 141 : 126, ds4 ? 53 : 44, 14, ds4 ? 30 : 22);
    button("START", ds4 ? 340 : 354, ds4 ? 53 : 44, 14, ds4 ? 30 : 22);
  }

  function shoulder(left: boolean) {
    const centre = xbox ? 120 : 88;
    const x = left ? centre : 480 - centre;
    button(left ? "L1" : "R1", x, 12, 65, 17);
    const trigger = layer("pad-trigger", x, -14, 64, 15);
    trigger.textContent = xbox ? (left ? "LT" : "RT") : (left ? "L2" : "R2");
    buttons.set(left ? "L2" : "R2", trigger);
    return trigger;
  }
  const lt = shoulder(true);
  const rt = shoulder(false);

  // Cover the baked-in cap with its dark socket and move a crop of the actual cap.
  function stick(name: "L3" | "R3", x: number, y: number, size: number) {
    layer("pad-socket", x, y, size + 2);
    const cap = layer("pad-cap", x, y, size);
    Object.assign(cap.style, {
      backgroundImage: `url("${photo.getAttribute("src")}")`,
      backgroundSize: `${48000 / size}% auto`,
      backgroundPosition: `${100 * (x - size / 2) / (480 - size)}% ${100 * (y - size / 2) / (320 - size)}%`,
    });
    buttons.set(name, cap);
    return (p: { x: number; y: number }) => {
      cap.style.transform = `translate(${(p.x - 127.5) / 8}%, ${(p.y - 127.5) / 8}%)`;
    };
  }
  const left = xbox ? stick("L3", 115, 94, 59) : stick("L3", ds4 ? 162 : 163, ds4 ? 172 : edge ? 164 : 166, 60);
  const right = xbox ? stick("R3", 304, 167, 59) : stick("R3", ds4 ? 318 : 317, ds4 ? 172 : edge ? 164 : 166, 60);

  const lights: HTMLElement[] = [];
  const leds: HTMLElement[] = [];
  const dots: HTMLElement[] = [];
  let mic: HTMLElement | undefined;
  if (!xbox) {
    const touch = button("TOUCHPAD", 240, ds4 ? 71 : 61, ds4 ? 160 : 178, ds4 ? 91 : 98);
    touch.classList.add("pad-surface");
    for (let i = 0; i < 2; i++) {
      const dot = h("span", { class: "pad-touch", hidden: true });
      dots.push(dot);
      touch.append(dot);
    }
    if (ds4) {
      lights.push(layer("pad-light", 240, 39, 130, 3));
    } else {
      for (const x of [146, 334]) {
        const bar = layer("pad-light", x, 57, 5, 77);
        bar.style.transform = `rotate(${x < 240 ? -12 : 12}deg)`;
        lights.push(bar);
      }
      for (let i = -2; i <= 2; i++) leds.push(layer("pad-led", 240 + i * 10, 116, 6, 2));
      mic = button("MUTE", 240, 191, 24, 7);
    }
  }
  if (edge) {
    button("FN_LEFT", 167, 218, 27, 18);
    button("FN_RIGHT", 313, 218, 27, 18);
    button("PADDLE_LEFT", 76, 222, 20, 60);
    button("PADDLE_RIGHT", 404, 222, 20, 60);
  }

  function updateLights(feedback: Telemetry["feedback"]) {
    const { r, g, b } = feedback.light;
    for (const bar of lights) bar.style.color = r + g + b ? `rgb(${r} ${g} ${b})` : "#343946";
    leds.forEach((led, i) => led.classList.toggle("is-on", !!(feedback.player_leds & (1 << i))));
    mic?.classList.toggle("is-lit", feedback.mic_led);
  }

  return {
    el,
    updateLights,
    update({ input, feedback }: Telemetry) {
      for (const [name, node] of buttons) node.classList.toggle("is-on", !!(input.buttons & Button[name]));
      left(input.left_stick);
      right(input.right_stick);
      lt.style.setProperty("--level", `${input.left_trigger / 2.55}%`);
      rt.style.setProperty("--level", `${input.right_trigger / 2.55}%`);
      dots.forEach((dot, i) => {
        const p = input.touch[i];
        dot.hidden = !p.active;
        if (p.active) {
          dot.style.left = `${100 * Math.min(1, p.x / 1919)}%`;
          dot.style.top = `${100 * Math.min(1, p.y / (ds4 ? 942 : 1079))}%`;
        }
      });
      updateLights(feedback);
    },
  };
}
