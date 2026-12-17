// The controller page: everything to check that a pad works. Its live inputs, its state,
// the numbers behind each control, motion sensors, and what the pad is being sent, with
// buttons to test each motor.

import { store } from "../../app/state";
import { engine } from "../../api/engine";
import type { ControllerInfo, Telemetry } from "../../api/types";
import { append, clear, h } from "../../ui/dom";
import { button, note } from "../../ui/fields";
import { effectText, emulationText, hapticsText, hex, transportName } from "../../ui/format";
import { buildMotion } from "./motion";
import { buildPad } from "./pad";

export function renderController(el: HTMLElement, info: ControllerInfo): () => void {
  const pad = buildPad(info.kind);
  const nativeUsb = info.emulation.state === "native" && info.transport === "usb";
  const isPlayStation = info.kind !== "xbox" && info.kind !== "generic";

  const status = h("dl", { class: "facts" });
  const rate = h("dd", null, "—");
  const readouts = h("dl", { class: "readouts" + (isPlayStation ? " readouts-touch" : "") });
  const sent = h("dl", { class: "facts" });
  const rumbleLarge = meter();
  const rumbleSmall = meter();
  const hapticsLevel = meter();
  const isDualSense = info.kind === "dual_sense" || info.kind === "dual_sense_edge";

  const gyro = buildMotion("Gyroscope", 8000, (v) => String(v));
  const accel = buildMotion("Accelerometer", 16384, (v) => `${(v / 8192).toFixed(2)}g`);

  const drawStatus = () => {
    const c = store.current;
    if (!c) return;
    clear(status);
    append(status, [
      fact("Status", h("span", { class: "state-on" }, h("span", { class: "dot dot-on", "aria-hidden": "true" }), "Connected")),
      fact("Transport", transportName[c.transport]),
      h("div", null, h("dt", null, "Report rate"), rate),
      fact("Emulation", emulationText(c)),
      fact("Player slot", c.player !== null ? String(c.player + 1) : "—"),
      c.transport !== "x_input" ? fact("Physical device", c.hiding_problem ? "Unconfirmed" : c.hidden ? "Hidden" : "Visible") : null,
      isDualSense ? fact("Audio haptics", c.haptics.state === "active" ? h("span", { title: c.haptics.detail }, "Active") : hapticsText(c.haptics)) : null,
      c.hiding_problem ? fact("HidHide", h("span", { class: "pill-warning" }, "Check Emulation")) : null,
    ]);
  };

  const test = (large: number, small: number) => () =>
    engine.testRumble(info.id, large, small, 900).catch((err) => console.error(err));

  el.append(
    h(
      "div",
      { class: "controller-page" },
      h(
        "div",
        { class: "controller-main" },
        h("div", { class: "stage" }, h("div", { class: "stage-pad" }, pad.el), readouts),
        isPlayStation ? h("div", { class: "motion-row" }, gyro.el, accel.el) : null,
        nativeUsb ? null : h(
          "section",
          { class: "section section-row" },
          h("h2", { class: "section-title" }, "Rumble test"),
          h("div", { class: "button-row" }, button("Left motor", test(255, 0)), button("Right motor", test(0, 255)), button("Both", test(255, 255), "primary")),
        ),
      ),
      h(
        "div",
        { class: "side" },
        h("section", { class: "section" }, h("h2", { class: "section-title" }, "Connection"), status),
        nativeUsb ? note("The game controls speaker effects, lights, triggers and haptics. Switch modes under Emulation to resume app controls.") : h(
          "section",
          { class: "section" },
          h("h2", { class: "section-title" }, "Feedback"),
          h(
            "div",
            { class: "meters" },
            h("span", { class: "meter-label" }, "Large motor"),
            rumbleLarge.el,
            h("span", { class: "meter-label" }, "Small motor"),
            rumbleSmall.el,
            isDualSense ? h("span", { class: "meter-label" }, "Audio haptics") : null,
            isDualSense ? hapticsLevel.el : null,
          ),
          sent,
        ),
      ),
    ),
  );
  drawStatus();

  const onFrame = (t: Telemetry) => {
    pad.update(t);
    rate.textContent = t.report_rate ? `${t.report_rate} Hz` : "—";
    drawReadouts(readouts, t, isPlayStation);
    if (!nativeUsb) {
      rumbleLarge.set(t.feedback.rumble.large);
      rumbleSmall.set(t.feedback.rumble.small);
      hapticsLevel.set(t.feedback.haptics_level);
      drawSent(sent, t, info);
    }
    if (isPlayStation) {
      gyro.push(t.input.motion.gyro);
      accel.push(t.input.motion.accel);
    }
  };
  if (store.telemetry) onFrame(store.telemetry);
  const stopFrames = store.onTelemetry(onFrame);
  const stopStatus = store.subscribe(drawStatus);
  return () => {
    stopFrames();
    stopStatus();
  };
}

function fact(label: string, value: string | Node | null) {
  return h("div", null, h("dt", null, label), h("dd", null, value));
}

function meter() {
  const bar = h("span", { class: "meter-fill" });
  const value = h("span", { class: "meter-value" }, "0");
  const el = h("span", { class: "meter", role: "meter", "aria-valuemin": 0, "aria-valuemax": 255 }, h("span", { class: "meter-track" }, bar), value);
  return {
    el,
    set(v: number) {
      bar.style.width = `${(v / 255) * 100}%`;
      value.textContent = String(v);
      el.setAttribute("aria-valuenow", String(v));
    },
  };
}

function drawReadouts(el: HTMLElement, t: Telemetry, playstation: boolean): void {
  const i = t.input;
  const touch = i.touch
    .map((p, n) => (p.active ? `${n + 1}: ${p.x}, ${p.y}` : null))
    .filter(Boolean)
    .join("  ");
  clear(el);
  append(el, [
    fact("Left stick", `${i.left_stick.x}, ${i.left_stick.y}`),
    fact("Right stick", `${i.right_stick.x}, ${i.right_stick.y}`),
    fact(playstation ? "L2" : "LT", String(i.left_trigger)),
    fact(playstation ? "R2" : "RT", String(i.right_trigger)),
    playstation ? fact("Touchpad", touch || "—") : null,
  ]);
}

function drawSent(el: HTMLElement, t: Telemetry, info: ControllerInfo): void {
  const f = t.feedback;
  const swatch = h("span", { class: "swatch", style: { background: hex(f.light) } });
  clear(el);
  append(el, [
    fact("Game rumble", `${f.game_rumble.large} / ${f.game_rumble.small}`),
    info.kind !== "xbox" ? fact("Light bar", h("span", { class: "swatch-row" }, swatch, hex(f.light))) : null,
  ]);
  if (info.kind === "dual_sense" || info.kind === "dual_sense_edge") {
    el.append(
      fact("Left trigger", effectText(f.left_trigger)),
      fact("Right trigger", effectText(f.right_trigger)),
      fact("Mute light", f.mic_led ? "on" : "off"),
    );
  }
}
