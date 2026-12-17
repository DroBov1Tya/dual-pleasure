// The engine's words as they reach the window: mirrors of dp_protocol, serialised by serde.

export type ControllerKind = "dual_sense" | "dual_sense_edge" | "dual_shock4" | "xbox" | "generic";
export type Transport = "usb" | "bluetooth" | "x_input";
export type ChargeState = "discharging" | "charging" | "full";
export type EmulationTarget = "off" | "native_usb" | "xbox360" | "dual_shock4" | "dual_sense";

export interface Battery {
  percent: number;
  charge: ChargeState;
}

export type EmulationState =
  | { state: "native" }
  | { state: "off" }
  | { state: "starting"; detail: EmulationTarget }
  | { state: "active"; detail: EmulationTarget }
  | { state: "failed"; detail: string };

export type HapticsState =
  | { state: "off" }
  | { state: "active"; detail: string }
  | { state: "unavailable"; detail: string }
  | { state: "failed"; detail: string };

export interface HapticsSettings {
  enabled: boolean;
  gain: number;
  cutoff_hz: number;
  impact_focus: boolean;
  device: string | null;
}

export interface ControllerInfo {
  id: string;
  kind: ControllerKind;
  transport: Transport;
  battery: Battery | null;
  emulation: EmulationState;
  player: number | null;
  hidden: boolean;
  hiding_problem: string | null;
  haptics: HapticsState;
  details: ControllerDetails;
}

export interface ControllerDetails {
  name: string | null;
  manufacturer: string | null;
  vendor_id: number;
  product_id: number;
  serial: string | null;
  firmware: string | null;
  path: string | null;
  connected_at_ms: number;
  virtual_port: number | null;
  layout: string | null;
}

export interface Stick {
  x: number;
  y: number;
}

export interface TouchPoint {
  active: boolean;
  x: number;
  y: number;
}

export interface InputState {
  left_stick: Stick;
  right_stick: Stick;
  left_trigger: number;
  right_trigger: number;
  buttons: number;
  touch: [TouchPoint, TouchPoint];
  motion: { gyro: [number, number, number]; accel: [number, number, number] };
}

export interface Color {
  r: number;
  g: number;
  b: number;
}

export interface Rumble {
  large: number;
  small: number;
}

export type TriggerEffect =
  | { mode: "off" }
  | { mode: "feedback"; start: number; strength: number }
  | { mode: "weapon"; start: number; end: number; strength: number }
  | { mode: "vibration"; position: number; amplitude: number; frequency: number }
  | { mode: "bow"; start: number; end: number; strength: number; snap_force: number }
  | { mode: "galloping"; start: number; end: number; first_foot: number; second_foot: number; frequency: number }
  | { mode: "machine"; start: number; end: number; amplitude_a: number; amplitude_b: number; frequency: number; period: number }
  | { mode: "slope"; start: number; end: number; start_strength: number; end_strength: number }
  | { mode: "multi_feedback"; strengths: number[] }
  | { mode: "multi_vibration"; frequency: number; amplitudes: number[] }
  | { mode: "raw"; bytes: number[] };

export type TriggerMode = TriggerEffect["mode"];

export interface FeedbackState {
  rumble: Rumble;
  game_rumble: Rumble;
  light: Color;
  player_leds: number;
  mic_led: boolean;
  left_trigger: TriggerEffect;
  right_trigger: TriggerEffect;
  haptics_level: number;
}

export interface Telemetry {
  bass_peaks: [number, number] | null;
  xbox: { lt: number; rx: number; ry: number; samples: number; peak_rx: number; peak_ry: number } | null;
  input: InputState;
  feedback: FeedbackState;
  report_rate: number;
}

export type LightEffect =
  | { kind: "static" }
  | { kind: "breathing"; period_ms: number }
  | { kind: "rainbow"; period_ms: number }
  | { kind: "battery" }
  | { kind: "off" };

export type PlayerLeds = { kind: "player" } | { kind: "battery" } | { kind: "off" } | { kind: "custom"; mask: number };
export type PlayerLedBrightness = "high" | "medium" | "low";
export type MicLed = "toggle" | "off" | "on" | "pulse";
export type TouchpadClick = "back" | "guide" | "none";

export interface LightSettings {
  color: Color;
  brightness: number;
  effect: LightEffect;
  follow_game: boolean;
  player_leds: PlayerLeds;
  player_led_brightness: PlayerLedBrightness;
  mic_led: MicLed;
}

export interface ControllerSettings {
  emulation: EmulationTarget;
  hide_from_games: boolean;
  rumble: { intensity: number; improved_emulation: boolean };
  triggers: {
    left: TriggerEffect;
    right: TriggerEffect;
    rumble_to_triggers: boolean;
    rumble_to_triggers_strength: number;
    allow_remote: boolean;
  };
  sticks: { left_deadzone: number; right_deadzone: number };
  light: LightSettings;
  touchpad_click: TouchpadClick;
  haptics: HapticsSettings;
}

export interface AppSettings {
  close_to_tray: boolean;
  start_minimized: boolean;
  remote_api: { enabled: boolean; port: number };
}

export type DriverState =
  | { state: "ready" }
  | { state: "missing" }
  | { state: "unsupported" }
  | { state: "error"; detail: string };

export interface SystemStatus {
  hidhide: DriverState;
  usbip: DriverState;
  remote_api_port: number | null;
  settings_path: string;
}

/** Button bits, as dp_protocol::input::Buttons. */
export const Button = {
  SOUTH: 1 << 0,
  EAST: 1 << 1,
  WEST: 1 << 2,
  NORTH: 1 << 3,
  L1: 1 << 4,
  R1: 1 << 5,
  L2: 1 << 6,
  R2: 1 << 7,
  SELECT: 1 << 8,
  START: 1 << 9,
  L3: 1 << 10,
  R3: 1 << 11,
  HOME: 1 << 12,
  TOUCHPAD: 1 << 13,
  MUTE: 1 << 14,
  DPAD_UP: 1 << 15,
  DPAD_DOWN: 1 << 16,
  DPAD_LEFT: 1 << 17,
  DPAD_RIGHT: 1 << 18,
  FN_LEFT: 1 << 19,
  FN_RIGHT: 1 << 20,
  PADDLE_LEFT: 1 << 21,
  PADDLE_RIGHT: 1 << 22,
} as const;
export type ButtonName = keyof typeof Button;
