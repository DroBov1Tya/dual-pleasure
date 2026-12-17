// How engine values read in Russian.

import type { Battery, Color, ControllerInfo, ControllerKind, DriverState, EmulationTarget, HapticsState, Transport, TriggerEffect } from "../api/types";

export const kindName: Record<ControllerKind, string> = {
  dual_sense: "DualSense",
  dual_sense_edge: "DualSense Edge",
  dual_shock4: "DualShock 4",
  xbox: "Xbox",
};

export const transportName: Record<Transport, string> = {
  usb: "USB",
  bluetooth: "Bluetooth",
  x_input: "XInput",
};

export const targetName: Record<EmulationTarget, string> = {
  off: "Выключена",
  xbox360: "Xbox 360",
  dual_shock4: "DualShock 4",
  dual_sense: "Проводной DualSense",
};

export function batteryText(b: Battery | null): string {
  if (!b) return "нет данных";
  if (b.charge === "full") return "100%, заряжен";
  if (b.charge === "charging") return `${b.percent}%, заряжается`;
  return `${b.percent}%`;
}

export function emulationText(info: ControllerInfo): string {
  const e = info.emulation;
  switch (e.state) {
    case "native":
      return "Не нужна: игры видят геймпад сами";
    case "off":
      return "Выключена";
    case "starting":
      return `${targetName[e.detail]}, подключается…`;
    case "active":
      return `${targetName[e.detail]}, работает`;
    case "failed":
      return `Не запустилась: ${e.detail}`;
  }
}

export function driverText(d: DriverState): string {
  switch (d.state) {
    case "ready":
      return "установлен";
    case "missing":
      return "не установлен";
    case "unsupported":
      return "только в Windows";
    case "error":
      return d.detail;
  }
}

export function hex(c: Color): string {
  return "#" + [c.r, c.g, c.b].map((v) => v.toString(16).padStart(2, "0")).join("");
}

export function fromHex(value: string): Color {
  const n = parseInt(value.slice(1), 16);
  return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
}

export const triggerModeName: Record<TriggerEffect["mode"], string> = {
  off: "Без эффекта",
  feedback: "Сопротивление",
  weapon: "Спуск оружия",
  vibration: "Вибрация",
  bow: "Тетива лука",
  galloping: "Галоп",
  machine: "Пулемёт",
  slope: "Нарастающее сопротивление",
  multi_feedback: "Сопротивление по зонам",
  multi_vibration: "Вибрация по зонам",
  raw: "Сырые байты",
};

export function effectText(e: TriggerEffect): string {
  return triggerModeName[e.mode];
}

export function shortId(id: string): string {
  return id.startsWith("xinput-") ? `слот ${Number(id.slice(7)) + 1}` : id.toUpperCase();
}

export function hapticsText(h: HapticsState): string {
  switch (h.state) {
    case "off":
      return "Выключена";
    case "active":
      return `Работает: ${h.detail}`;
    case "unavailable":
      return `Недоступна: ${h.detail}`;
    case "failed":
      return `Не запустилась: ${h.detail}`;
  }
}
