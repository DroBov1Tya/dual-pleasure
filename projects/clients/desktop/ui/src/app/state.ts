// What the window knows: the controllers, which one is open, its settings, and a live feed
// of its telemetry. Pages read from here and write settings through here.

import { engine } from "../api/engine";
import type { ControllerInfo, ControllerSettings, Telemetry } from "../api/types";

type Listener = () => void;

class Store {
  controllers: ControllerInfo[] = [];
  selected: string | null = null;
  /** The page shown in the main area. */
  view: "controller" | "app" = "controller";
  tab = "controller";
  settings = new Map<string, ControllerSettings>();
  telemetry: Telemetry | null = null;

  private listeners = new Set<Listener>();
  private telemetryListeners = new Set<(t: Telemetry) => void>();
  private saveTimers = new Map<string, number>();

  subscribe(f: Listener): () => void {
    this.listeners.add(f);
    return () => this.listeners.delete(f);
  }

  onTelemetry(f: (t: Telemetry) => void): () => void {
    this.telemetryListeners.add(f);
    return () => this.telemetryListeners.delete(f);
  }

  private notify(): void {
    for (const f of this.listeners) f();
  }

  get current(): ControllerInfo | null {
    return this.controllers.find((c) => c.id === this.selected) ?? null;
  }

  setControllers(list: ControllerInfo[]): void {
    this.controllers = list;
    if (!this.selected || !list.some((c) => c.id === this.selected)) {
      this.selected = list[0]?.id ?? null;
      this.telemetry = null;
    }
    this.notify();
  }

  select(id: string): void {
    if (this.selected === id && this.view === "controller") return;
    this.selected = id;
    this.view = "controller";
    this.telemetry = null;
    this.notify();
  }

  open(view: "controller" | "app", tab?: string): void {
    this.view = view;
    if (tab) this.tab = tab;
    this.notify();
  }

  async loadSettings(id: string): Promise<ControllerSettings> {
    const cached = this.settings.get(id);
    if (cached) return cached;
    const fresh = await engine.controllerSettings(id);
    this.settings.set(id, fresh);
    return fresh;
  }

  /** Changes a controller's settings: applied by the engine at once, saved shortly after. */
  edit(id: string, change: (s: ControllerSettings) => void): void {
    const s = this.settings.get(id);
    if (!s) return;
    change(s);
    window.clearTimeout(this.saveTimers.get(id));
    this.saveTimers.set(
      id,
      window.setTimeout(() => {
        engine.setControllerSettings(id, s).catch((err) => console.error("saving settings", err));
      }, 60),
    );
  }

  /** Polls the open controller's telemetry once per frame, one request at a time. */
  startTelemetry(): void {
    let busy = false;
    const tick = async () => {
      const id = this.selected;
      if (id && !busy && !document.hidden) {
        busy = true;
        try {
          const t = await engine.telemetry(id);
          if (t && id === this.selected) {
            this.telemetry = t;
            for (const f of this.telemetryListeners) f(t);
          }
        } catch (err) {
          console.error("telemetry", err);
        } finally {
          busy = false;
        }
      }
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  }
}

export const store = new Store();
