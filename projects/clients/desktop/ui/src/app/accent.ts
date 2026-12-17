// The pad's light bar colour drives the glow of held buttons and the summary's avatar, so
// the window shows the colour the pad shows. The interface's own accent stays fixed.

import type { Color } from "../api/types";

const FALLBACK = "#4d7cfe";

export function applyPadGlow(c: Color | null): void {
  const root = document.documentElement.style;
  if (!c) {
    root.setProperty("--pad-glow", FALLBACK);
    return;
  }
  const luminance = (0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b) / 255;
  root.setProperty("--pad-glow", luminance < 0.08 ? FALLBACK : `rgb(${c.r} ${c.g} ${c.b})`);
}
