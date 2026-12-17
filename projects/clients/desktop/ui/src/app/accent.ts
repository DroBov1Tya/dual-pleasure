// The window's accent follows the light bar of the open controller, so the app glows in the
// colour the pad shows. A colour too dark to read falls back to the house blue.

import type { Color } from "../api/types";

const FALLBACK = "#4a6cff";

export function applyAccent(c: Color | null): void {
  const root = document.documentElement.style;
  if (!c) {
    root.setProperty("--accent", FALLBACK);
    return;
  }
  const luminance = (0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b) / 255;
  root.setProperty("--accent", luminance < 0.08 ? FALLBACK : `rgb(${c.r} ${c.g} ${c.b})`);
}
