// Rumble: how strongly the game's rumble is felt, and a way to try each motor.

import { engine } from "../../api/engine";
import { store } from "../../app/state";
import type { ControllerInfo } from "../../api/types";
import { h } from "../../ui/dom";
import { button, field, note, section, select, slider, toggleRow } from "../../ui/fields";
import { hapticsText } from "../../ui/format";

const AUTO = "";

export async function renderRumble(el: HTMLElement, info: ControllerInfo): Promise<void | (() => void)> {
  const test = { large: 200, small: 200, ms: 1000 };
  const tester = section(
    "Проверка моторов",
    field("Большой мотор", slider({ value: test.large, min: 0, max: 255, onInput: (v) => (test.large = v) })),
    field("Малый мотор", slider({ value: test.small, min: 0, max: 255, onInput: (v) => (test.small = v) })),
    field("Длительность", slider({ value: test.ms, min: 100, max: 5000, step: 100, format: (v) => `${(v / 1000).toFixed(1)} с`, onInput: (v) => (test.ms = v) })),
    h(
      "div",
      { class: "button-row" },
      button("Включить вибрацию", () => engine.testRumble(info.id, test.large, test.small, test.ms).catch((err) => console.error(err)), "primary"),
    ),
  );

  if (info.kind === "xbox") {
    el.append(note("Xbox-геймпад получает вибрацию от игр напрямую. Здесь можно проверить, что моторы работают."), tester);
    return;
  }

  const settings = await store.loadSettings(info.id);
  const r = settings.rumble;
  const edit = (f: () => void) => store.edit(info.id, f);
  const isDualSense = info.kind === "dual_sense" || info.kind === "dual_sense_edge";

  el.append(
    section(
      "Вибрация в играх",
      field(
        "Сила",
        slider({ value: r.intensity, min: 0, max: 200, step: 5, unit: "%", onInput: (v) => edit(() => (r.intensity = v)) }),
        "100% — как просит игра. Выше — сильнее, до двукратной.",
      ),
      isDualSense
        ? toggleRow(
            "Улучшенная эмуляция моторов",
            r.improved_emulation,
            (v) => edit(() => (r.improved_emulation = v)),
            "Вибрация DualSense ощущается ближе к классическим моторам. Нужна прошивка 2.24 или новее; на старой включается обычный режим.",
          )
        : null,
    ),
  );
  let stop: (() => void) | undefined;
  if (isDualSense) {
    const outputs = await engine.audioOutputs().catch(() => [] as string[]);
    const built = hapticsSection(info.id, outputs);
    el.append(built.el);
    stop = built.stop;
  }
  el.append(tester);
  return stop;
}

/** Haptics from sound: Windows' sound, low end only, into the DualSense's actuators. */
function hapticsSection(id: string, outputs: string[]): { el: HTMLElement; stop: () => void } {
  const settings = store.settings.get(id)!;
  const hp = settings.haptics;
  const edit = (f: () => void) => store.edit(id, f);

  const status = h("p", { class: "haptics-status" });
  const showStatus = () => {
    const c = store.controllers.find((x) => x.id === id);
    if (!c) return;
    status.textContent = hapticsText(c.haptics);
    status.dataset.state = c.haptics.state;
  };
  showStatus();
  const stop = store.subscribe(showStatus);

  const known = hp.device && !outputs.includes(hp.device) ? [...outputs, hp.device] : outputs;
  const device = select<string>(
    hp.device ?? AUTO,
    [[AUTO, "Автоматически: первый DualSense"], ...known.map((n) => [n, n] as [string, string])],
    (v) => edit(() => (hp.device = v === AUTO ? null : v)),
  );

  const el = section(
    "Тактильная отдача из звука",
    note(
      "Звук игры превращается в отдачу в руках: низкие частоты — взрывы, двигатели, удары — уходят на вибромоторы DualSense, как в играх для PS5. Работает по кабелю и по Bluetooth. Звук Windows при этом должен идти не на сам контроллер, а на колонки или наушники.",
    ),
    toggleRow(
      "Включить отдачу из звука",
      hp.enabled,
      (v) => edit(() => (hp.enabled = v)),
      "Для игр с родной поддержкой DualSense выключите: они управляют отдачей сами. В режиме «Проводной DualSense» отдача берётся из игры, а не из звука.",
    ),
    status,
    field("Аудиовыход контроллера", device, "Нужен только при подключении кабелем. По Bluetooth отдача идёт напрямую через контроллер."),
    field("Сила", slider({ value: hp.gain, min: 0, max: 400, step: 10, unit: "%", onInput: (v) => edit(() => (hp.gain = v)) })),
    field(
      "Частота среза",
      slider({ value: hp.cutoff_hz, min: 40, max: 400, step: 10, unit: " Гц", onInput: (v) => edit(() => (hp.cutoff_hz = v)) }),
      "Всё, что выше, не передаётся. Меньше — только глухие удары, больше — отдача от шагов и выстрелов.",
    ),
  );
  return { el, stop };
}
