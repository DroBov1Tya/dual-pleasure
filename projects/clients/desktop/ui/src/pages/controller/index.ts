// The controller page: everything to check that a pad works. Its live schematic, its state,
// the numbers behind each control, motion sensors, and what the pad is being sent, with
// buttons to test each motor.

import { store } from "../../app/state";
import { engine } from "../../api/engine";
import type { ControllerInfo, Telemetry } from "../../api/types";
import { append, clear, h } from "../../ui/dom";
import { button } from "../../ui/fields";
import { batteryText, effectText, emulationText, hapticsText, hex, shortId, transportName } from "../../ui/format";
import { buildMotion } from "./motion";
import { buildPad } from "./pad";

export function renderController(el: HTMLElement, info: ControllerInfo): () => void {
  const pad = buildPad(info.kind);
  const isPlayStation = info.kind !== "xbox";

  const status = h("dl", { class: "facts" });
  const rate = h("dd", null, "—");
  const readouts = h("dl", { class: "readouts" });
  const sent = h("dl", { class: "facts" });
  const rumbleLarge = meter();
  const rumbleSmall = meter();
  const hapticsLevel = meter();
  const isDualSense = info.kind === "dual_sense" || info.kind === "dual_sense_edge";

  const gyro = buildMotion("Гироскоп", 8000, (v) => String(v));
  const accel = buildMotion("Акселерометр", 16384, (v) => `${(v / 8192).toFixed(2)}g`);

  const drawStatus = () => {
    const c = store.current;
    if (!c) return;
    clear(status);
    append(status, [
      fact("Состояние", h("span", { class: "state-on" }, h("span", { class: "dot dot-on", "aria-hidden": "true" }), "Подключён")),
      fact("Связь", transportName[c.transport]),
      fact("Заряд", batteryText(c.battery)),
      h("div", null, h("dt", null, "Частота отчётов"), rate),
      fact("Эмуляция", emulationText(c)),
      fact("Слот игрока", c.player !== null ? String(c.player + 1) : "—"),
      isPlayStation ? fact("Скрыт от игр", c.hidden ? "да" : "нет") : null,
      isDualSense ? fact("Отдача из звука", hapticsText(c.haptics)) : null,
      fact("Идентификатор", shortId(c.id)),
    ]);
  };

  const test = (large: number, small: number) => () =>
    engine.testRumble(info.id, large, small, 900).catch((err) => console.error(err));

  el.append(
    h(
      "div",
      { class: "controller-page" },
      h("div", { class: "stage" }, pad.svg, readouts),
      h(
        "div",
        { class: "side" },
        h("section", { class: "section" }, h("h2", { class: "section-title" }, "Состояние"), status),
        h(
          "section",
          { class: "section" },
          h("h2", { class: "section-title" }, "Что получает контроллер"),
          h(
            "div",
            { class: "meters" },
            h("span", null, "Большой мотор"),
            rumbleLarge.el,
            h("span", null, "Малый мотор"),
            rumbleSmall.el,
            isDualSense ? h("span", null, "Отдача из звука") : null,
            isDualSense ? hapticsLevel.el : null,
          ),
          sent,
        ),
        h(
          "section",
          { class: "section" },
          h("h2", { class: "section-title" }, "Проверка вибрации"),
          h("div", { class: "button-row" }, button("Левый мотор", test(255, 0)), button("Правый мотор", test(0, 255)), button("Оба", test(255, 255), "primary")),
        ),
      ),
      isPlayStation ? h("div", { class: "motion-row" }, gyro.el, accel.el) : null,
    ),
  );
  drawStatus();

  const onFrame = (t: Telemetry) => {
    pad.update(t);
    rate.textContent = t.report_rate ? `${t.report_rate} Гц` : "—";
    drawReadouts(readouts, t, isPlayStation);
    rumbleLarge.set(t.feedback.rumble.large);
    rumbleSmall.set(t.feedback.rumble.small);
    hapticsLevel.set(t.feedback.haptics_level);
    drawSent(sent, t, info);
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
    fact("Левый стик", `${i.left_stick.x}, ${i.left_stick.y}`),
    fact("Правый стик", `${i.right_stick.x}, ${i.right_stick.y}`),
    fact(playstation ? "L2" : "LT", String(i.left_trigger)),
    fact(playstation ? "R2" : "RT", String(i.right_trigger)),
    playstation ? fact("Касания", touch || "нет") : null,
  ]);
}

function drawSent(el: HTMLElement, t: Telemetry, info: ControllerInfo): void {
  const f = t.feedback;
  const swatch = h("span", { class: "swatch", style: { background: hex(f.light) } });
  clear(el);
  append(el, [
    fact("Игра просит", `${f.game_rumble.large} / ${f.game_rumble.small}`),
    info.kind !== "xbox" ? fact("Световая панель", h("span", { class: "swatch-row" }, swatch, hex(f.light))) : null,
  ]);
  if (info.kind === "dual_sense" || info.kind === "dual_sense_edge") {
    el.append(
      fact("Левый триггер", effectText(f.left_trigger)),
      fact("Правый триггер", effectText(f.right_trigger)),
      fact("Индикатор микрофона", f.mic_led ? "горит" : "не горит"),
    );
  }
}
