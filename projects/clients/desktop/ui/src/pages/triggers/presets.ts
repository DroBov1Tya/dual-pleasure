// Ready-made trigger effects, and the defaults each mode starts from.

import type { TriggerEffect, TriggerMode } from "../../api/types";

export const PRESETS: { name: string; effect: TriggerEffect }[] = [
  { name: "Pistol", effect: { mode: "weapon", start: 3, end: 5, strength: 8 } },
  { name: "Stiff trigger", effect: { mode: "weapon", start: 2, end: 7, strength: 8 } },
  { name: "Assault rifle", effect: { mode: "vibration", position: 3, amplitude: 8, frequency: 18 } },
  { name: "Machine gun", effect: { mode: "machine", start: 1, end: 9, amplitude_a: 7, amplitude_b: 3, frequency: 12, period: 4 } },
  { name: "Bow", effect: { mode: "bow", start: 1, end: 6, strength: 6, snap_force: 8 } },
  { name: "Galloping", effect: { mode: "galloping", start: 0, end: 9, first_foot: 2, second_foot: 5, frequency: 4 } },
  { name: "Gas pedal", effect: { mode: "slope", start: 0, end: 9, start_strength: 1, end_strength: 6 } },
  { name: "Brake", effect: { mode: "feedback", start: 2, strength: 7 } },
  { name: "Soft", effect: { mode: "feedback", start: 0, strength: 2 } },
  { name: "No effect", effect: { mode: "off" } },
];

export function defaultFor(mode: TriggerMode): TriggerEffect {
  switch (mode) {
    case "off":
      return { mode };
    case "feedback":
      return { mode, start: 3, strength: 5 };
    case "weapon":
      return { mode, start: 3, end: 5, strength: 8 };
    case "vibration":
      return { mode, position: 2, amplitude: 6, frequency: 30 };
    case "bow":
      return { mode, start: 1, end: 6, strength: 6, snap_force: 8 };
    case "galloping":
      return { mode, start: 0, end: 9, first_foot: 2, second_foot: 5, frequency: 4 };
    case "machine":
      return { mode, start: 1, end: 9, amplitude_a: 7, amplitude_b: 3, frequency: 12, period: 4 };
    case "slope":
      return { mode, start: 0, end: 9, start_strength: 1, end_strength: 6 };
    case "multi_feedback":
      return { mode, strengths: [0, 0, 2, 3, 4, 5, 6, 7, 8, 8] };
    case "multi_vibration":
      return { mode, frequency: 30, amplitudes: [0, 0, 2, 3, 4, 5, 6, 7, 8, 8] };
    case "raw":
      return { mode, bytes: [5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] };
  }
}

/** Per-parameter ranges and Russian names, for the editor. */
export const PARAMS: Record<string, { label: string; min: number; max: number; unit?: string }> = {
  start: { label: "Start", min: 0, max: 9 },
  end: { label: "End", min: 1, max: 9 },
  position: { label: "From position", min: 0, max: 9 },
  strength: { label: "Strength", min: 1, max: 8 },
  amplitude: { label: "Amplitude", min: 1, max: 8 },
  frequency: { label: "Frequency", min: 1, max: 255, unit: " Hz" },
  snap_force: { label: "Snap force", min: 1, max: 8 },
  first_foot: { label: "First beat", min: 0, max: 6 },
  second_foot: { label: "Second beat", min: 1, max: 7 },
  amplitude_a: { label: "Amplitude A", min: 0, max: 7 },
  amplitude_b: { label: "Amplitude B", min: 0, max: 7 },
  period: { label: "Period", min: 0, max: 255 },
  start_strength: { label: "Strength at start", min: 1, max: 8 },
  end_strength: { label: "Strength at end", min: 1, max: 8 },
};

/** The force each of the ten zones gets, 0..8, for the zone strip. */
export function zones(e: TriggerEffect): number[] {
  const z = new Array(10).fill(0);
  switch (e.mode) {
    case "feedback":
      for (let i = e.start; i < 10; i++) z[i] = e.strength;
      break;
    case "vibration":
      for (let i = e.position; i < 10; i++) z[i] = e.amplitude;
      break;
    case "weapon":
    case "bow":
      for (let i = e.start; i <= Math.min(9, e.end); i++) z[i] = e.strength;
      break;
    case "galloping":
      for (let i = e.start; i <= Math.min(9, e.end); i++) z[i] = 4;
      break;
    case "machine":
      for (let i = e.start; i <= Math.min(9, e.end); i++) z[i] = Math.max(e.amplitude_a, e.amplitude_b) + 1;
      break;
    case "slope":
      for (let i = e.start; i < 10; i++) {
        const t = Math.min(1, (i - e.start) / Math.max(1, e.end - e.start));
        z[i] = Math.round(e.start_strength + (e.end_strength - e.start_strength) * t);
      }
      break;
    case "multi_feedback":
      return [...e.strengths];
    case "multi_vibration":
      return [...e.amplitudes];
  }
  return z;
}
