// Every call the window makes to the engine, and the events it hears from it.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { demo } from "./demo";
import type { AppSettings, ControllerInfo, ControllerSettings, SystemStatus, Telemetry, TriggerEffect } from "./types";

const tauri = {
  triggerZones: (effect: TriggerEffect) => invoke<number[]>("trigger_zones", { effect }),
  listControllers: () => invoke<ControllerInfo[]>("list_controllers"),
  telemetry: (id: string) => invoke<Telemetry | null>("telemetry", { id }),
  testRumble: (id: string, large: number, small: number, ms: number) =>
    invoke<void>("test_rumble", { id, large, small, ms }),
  controllerSettings: (id: string) => invoke<ControllerSettings>("controller_settings", { id }),
  setControllerSettings: (id: string, settings: ControllerSettings) =>
    invoke<void>("set_controller_settings", { id, settings }),
  appSettings: () => invoke<AppSettings>("app_settings"),
  setAppSettings: (settings: AppSettings) => invoke<void>("set_app_settings", { settings }),
  systemStatus: () => invoke<SystemStatus>("system_status"),
  audioOutputs: () => invoke<string[]>("audio_outputs"),
  onControllers: (f: (list: ControllerInfo[]) => void): Promise<UnlistenFn> =>
    listen<ControllerInfo[]>("controllers", (e) => f(e.payload)),
};

/** Inside the app, the real engine; in a plain browser during development, the demo. */
const inApp = "__TAURI_INTERNALS__" in window;
export const engine: typeof tauri = inApp || !import.meta.env.DEV ? tauri : demo;
