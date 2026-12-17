// A stand-in engine for opening the window in a plain browser (npm run dev): one DualSense
// whose sticks circle, buttons cycle and gyro sways, so the pages can be seen and styled
// without hardware. Never used inside the app.

import type { AppSettings, ControllerInfo, ControllerKind, ControllerSettings, SystemStatus, Telemetry } from "./types";

/** `?kind=xbox` or `?kind=dual_shock4` shows another model. */
const kind = (new URLSearchParams(location.search).get("kind") ?? "dual_sense") as ControllerKind;

const info: ControllerInfo = {
  id: "a0:5a:5e:12:34:56",
  kind,
  transport: "bluetooth",
  battery: { percent: 72, charge: "discharging" },
  emulation: { state: "active", detail: "xbox360" },
  player: 0,
  hidden: false,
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
  haptics: { enabled: true, gain: 100, cutoff_hz: 160, device: null },
};

let app: AppSettings = { close_to_tray: true, start_minimized: false, remote_api: { enabled: true, port: 6969 } };
let rumbleUntil = 0;

function telemetry(): Telemetry {
  const t = performance.now() / 1000;
  const wave = (f: number, p = 0) => Math.sin(t * f + p);
  const stick = (p: number) => ({ x: Math.round(128 + 110 * wave(1.3, p)), y: Math.round(128 + 110 * wave(1.3, p + Math.PI / 2)) });
  const rumbling = performance.now() < rumbleUntil;
  return {
    input: {
      left_stick: stick(0),
      right_stick: stick(2),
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
  };
}

export const demo = {
  listControllers: async () => [info],
  telemetry: async (_id: string) => telemetry(),
  testRumble: async (_id: string, _l: number, _s: number, ms: number) => {
    rumbleUntil = performance.now() + ms;
  },
  controllerSettings: async (_id: string) => structuredClone(settings),
  setControllerSettings: async (_id: string, s: ControllerSettings) => {
    Object.assign(settings, structuredClone(s));
  },
  appSettings: async () => structuredClone(app),
  setAppSettings: async (s: AppSettings) => {
    app = structuredClone(s);
  },
  systemStatus: async (): Promise<SystemStatus> => ({
    hidhide: { state: "missing" },
    usbip: { state: "ready" },
    remote_api_port: app.remote_api.enabled ? app.remote_api.port : null,
    settings_path: "C:\\Users\\you\\AppData\\Roaming\\DualPleasure\\settings.json",
  }),
  audioOutputs: async () => ["Speakers (Realtek Audio)", "Speakers (DualSense Wireless Controller)", "Headphones (USB Headset)"],
  onControllers: async (_f: (list: ControllerInfo[]) => void) => () => {},
};
