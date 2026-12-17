// The tabs of a controller, by what the model can do.

import type { ControllerInfo, ControllerKind } from "../api/types";
import { renderController } from "./controller";
import { renderDiagnostics } from "./diagnostics";
import { renderDetails } from "./details";
import { renderEmulation } from "./emulation";
import { renderLighting } from "./lighting";
import { renderRumble } from "./rumble";
import { renderTriggers } from "./triggers";

export { renderAppSettings } from "./app-settings";
export { renderEmpty } from "./empty";

export interface Page {
  id: string;
  title: string;
  /** Draws into `el`; may return a function that stops what it started. */
  render(el: HTMLElement, info: ControllerInfo): void | (() => void) | Promise<void | (() => void)>;
}

const controller: Page = { id: "controller", title: "Controller", render: renderController };
const lighting: Page = { id: "lighting", title: "Lighting", render: renderLighting };
const triggers: Page = { id: "triggers", title: "Triggers", render: renderTriggers };
const rumble: Page = { id: "rumble", title: "Vibration", render: renderRumble };
const emulation: Page = { id: "emulation", title: "Emulation", render: renderEmulation };
const diagnostics: Page = { id: "diagnostics", title: "Diagnostics", render: renderDiagnostics };
const details: Page = { id: "details", title: "Details", render: renderDetails };

export function pagesFor(kind: ControllerKind): Page[] {
  switch (kind) {
    case "dual_sense":
    case "dual_sense_edge":
      return [controller, lighting, triggers, rumble, emulation, diagnostics, details];
    case "dual_shock4":
      return [controller, lighting, rumble, emulation, diagnostics, details];
    case "xbox":
      return [controller, rumble, details];
    case "generic":
      return [controller, emulation, diagnostics, details];
  }
}
