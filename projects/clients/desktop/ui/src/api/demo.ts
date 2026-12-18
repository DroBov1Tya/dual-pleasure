// A stand-in engine for opening the window in a plain browser (npm run dev): one DualSense
// whose sticks circle, buttons cycle and gyro sways, so the pages can be seen and styled
// without hardware. Never used inside the app.

import type { AppSettings, ControllerInfo, ControllerKind, ControllerSettings, SystemStatus, Telemetry, TriggerEffect } from "./types";

/** `?kind=xbox` or `?kind=dual_shock4` shows another model. */
const kind = (new URLSearchParams(location.search).get("kind") ?? "dual_sense") as ControllerKind;

const info: ControllerInfo = {
  id: "a0:5a:5e:12:34:56",
  kind,
  transport: new URLSearchParams(location.search).get("transport") === "usb" ? "usb" : "bluetooth",
  battery: { percent: 72, charge: "discharging" },
  emulation: { state: "active", detail: "xbox360" },
  player: 0,
  hidden: true,
  hiding_problem: null,
  details: {
    name: "DualSense Wireless Controller",
    manufacturer: "Sony Interactive Entertainment",
    vendor_id: 0x054c,
    product_id: 0x0ce6,
    serial: null,
    firmware: "2.24",
    path: "\\\\?\\hid#{00001124-0000-1000-8000-00805f9b34fb}_vid&0002054c_pid&0ce6#9&1ab&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}",
    connected_at_ms: Date.now() - 754_000,
    virtual_port: 3,
    layout: null,
  },
  haptics: { state: "active", detail: "Speakers (DualSense Wireless Controller)" },
};

const settings: ControllerSettings = {
  emulation: "xbox360",
  hide_from_games: false,
  rumble: { intensity: 100, improved_emulation: true },
  triggers: { left: { mode: "off" }, right: { mode: "weapon", start: 3, end: 5, strength: 8 }, rumble_to_triggers: false, rumble_to_triggers_strength: 60, allow_remote: true },
  sticks: { left_deadzone: 5, right_deadzone: 5 },
  light: { color: { r: 64, g: 96, b: 255 }, brightness: 100, effect: { kind: "static" }, follow_game: true, player_leds: { kind: "player" }, player_led_brightness: "high", mic_led: "toggle" },
  touchpad_click: "back",
  haptics: { enabled: true, gain: 100, cutoff_hz: 160, impact_focus: false, device: null },
};

let app: AppSettings = { close_to_tray: true, start_minimized: false, remote_api: { enabled: true, port: 6969 } };
let rumbleUntil = 0;

function telemetry(): Telemetry {
  const t = performance.now() / 1000;
  const wave = (f: number, p = 0) => Math.sin(t * f + p);
  const stick = (p: number) => ({ x: Math.round(128 + 110 * wave(1.3, p)), y: Math.round(128 + 110 * wave(1.3, p + Math.PI / 2)) });
  const testing = !!document.querySelector("#tab-diagnostics[aria-selected=true]");
  const bed = 55 + 30 * wave(4);
  const hit = 160 * Math.exp(-7 * (t % 0.92));
  const rumbling = performance.now() < rumbleUntil;
  return {
    input: {
      left_stick: stick(0),
      right_stick: testing ? { x: 128, y: 128 } : stick(2),
      left_trigger: Math.round(127 + 127 * wave(0.9)),
      right_trigger: Math.round(127 + 127 * wave(0.7, 1)),
      buttons: 1 << Math.floor(t * 2) % 15,
      touch: [
        { active: wave(0.5) > 0, x: Math.round(960 + 800 * wave(0.8)), y: Math.round(540 + 400 * wave(1.1)) },
        { active: false, x: 0, y: 0 },
      ],
      motion: {
        gyro: [Math.round(3000 * wave(2)), Math.round(2000 * wave(1.4, 1)), Math.round(1200 * wave(3, 2))],
        accel: [Math.round(900 * wave(1)), Math.round(8192 + 600 * wave(1.7)), Math.round(500 * wave(0.6))],
      },
    },
    feedback: {
      rumble: rumbling ? { large: 255, small: 180 } : { large: 0, small: 0 },
      game_rumble: { large: 0, small: 0 },
      light: settings.light.color,
      player_leds: 0b00100,
      mic_led: Math.floor(t) % 4 < 2,
      left_trigger: settings.triggers.left,
      right_trigger: settings.triggers.right,
      haptics_level: Math.round(Math.max(0, 255 * Math.sin(t * 3) * Math.sin(t * 0.7))),
    },
    report_rate: 250,
    bass_peaks: settings.haptics.enabled ? [Math.round(bed + hit), Math.round(bed * (settings.haptics.impact_focus ? 0.16 : 1) + hit)] : null,
    xbox: settings.emulation === "xbox360" ? {
      lt: Math.round(127 + 127 * wave(0.9)),
      rx: testing ? 0 : Math.round(27500 * wave(1.3, 2)), ry: testing ? 0 : Math.round(-27500 * wave(1.3, 2 + Math.PI / 2)),
      peak_rx: testing ? 0 : 27500, peak_ry: testing ? 0 : 27500, samples: Math.floor(t * 250),
    } : null,
  };
}

let notify: ((list: ControllerInfo[]) => void) | undefined;

export const demo = {
  triggerZones: async (e: TriggerEffect) => zones(e),
  listControllers: async () => [info],
  telemetry: async (_id: string) => telemetry(),
  testRumble: async (_id: string, _l: number, _s: number, ms: number) => {
    rumbleUntil = performance.now() + ms;
  },
  controllerSettings: async (_id: string) => structuredClone(settings),
  setControllerSettings: async (_id: string, s: ControllerSettings) => {
    Object.assign(settings, structuredClone(s));
    const native = s.emulation === "native_usb";
    info.emulation = native ? { state: "native" } : s.emulation === "off" ? { state: "off" } : { state: "active", detail: s.emulation };
    info.hidden = !native && (s.hide_from_games || s.emulation !== "off");
    info.player = s.emulation === "xbox360" ? 0 : null;
    info.haptics = native || !s.haptics.enabled ? { state: "off" } : { state: "active", detail: "DualSense" };
    notify?.([info]);
  },
  appSettings: async () => structuredClone(app),
  setAppSettings: async (s: AppSettings) => {
    app = structuredClone(s);
  },
  systemStatus: async (): Promise<SystemStatus> => ({
    hidhide: { state: "ready" },
    usbip: { state: "ready" },
    remote_api_port: app.remote_api.enabled ? app.remote_api.port : null,
    settings_path: "C:\\Users\\you\\AppData\\Roaming\\DualPleasure\\settings.json",
  }),
  audioOutputs: async () => ["Speakers (Realtek Audio)", "Speakers (DualSense Wireless Controller)", "Headphones (USB Headset)"],
  onControllers: async (f: (list: ControllerInfo[]) => void) => {
    notify = f;
    return () => { notify = undefined; };
  },
};

/** The force each of the ten zones gets, 0..8, for the zone strip. */
function zones(e: TriggerEffect): number[] {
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
