// How engine values read in Russian.

import type { Battery, Color, ControllerInfo, ControllerKind, DriverState, EmulationTarget, HapticsState, Transport, TriggerEffect } from "../api/types";

export const kindName: Record<ControllerKind, string> = {
  dual_sense: "DualSense",
  dual_sense_edge: "DualSense Edge",
  dual_shock4: "DualShock 4",
  xbox: "Xbox",
  generic: "Gamepad",
};

export const transportName: Record<Transport, string> = {
  usb: "USB",
  bluetooth: "Bluetooth",
  x_input: "XInput",
};

export const targetName: Record<EmulationTarget, string> = {
  off: "Off",
  xbox360: "Xbox 360",
  dual_shock4: "DualShock 4",
  dual_sense: "Wired DualSense",
  native_usb: "Native USB",
};

export function batteryText(b: Battery | null): string {
  if (!b) return "unknown";
  if (b.charge === "full") return "100%, charged";
  if (b.charge === "charging") return `${b.percent}%, charging`;
  return `${b.percent}%`;
}

export function emulationText(info: ControllerInfo): string {
  const e = info.emulation;
  switch (e.state) {
    case "native":
      return info.kind === "xbox" ? "Native Xbox" : "Native USB";
    case "off":
      return "Off";
    case "starting":
      return `${targetName[e.detail]}, connecting…`;
    case "active":
      return `${targetName[e.detail]}, running`;
    case "failed":
      return `Did not start: ${e.detail}`;
  }
}

export function driverText(d: DriverState): string {
  switch (d.state) {
    case "ready":
      return "installed";
    case "missing":
      return "not installed";
    case "unsupported":
      return "Windows only";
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
  off: "No effect",
  feedback: "Resistance",
  weapon: "Weapon trigger",
  vibration: "Vibration",
  bow: "Bow",
  galloping: "Galloping",
  machine: "Machine gun",
  slope: "Rising resistance",
  multi_feedback: "Resistance per zone",
  multi_vibration: "Vibration per zone",
  raw: "Raw bytes",
};

export function effectText(e: TriggerEffect): string {
  return triggerModeName[e.mode];
}

export function shortId(id: string): string {
  return id.startsWith("xinput-") ? `slot ${Number(id.slice(7)) + 1}` : id.toUpperCase();
}

export function hapticsText(h: HapticsState): string {
  switch (h.state) {
    case "off":
      return "Off";
    case "active":
      return `Running: ${h.detail}`;
    case "unavailable":
      return `Unavailable: ${h.detail}`;
    case "failed":
      return `Did not start: ${h.detail}`;
  }
}
