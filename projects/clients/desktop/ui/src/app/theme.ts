// Dark or light. Dark is the default; "system" follows the operating system. The choice is
// the window's own and is kept on this machine.

export type ThemeChoice = "dark" | "light" | "system";

/** A point in the window, in CSS pixels: where a theme change was asked for. */
export interface Origin {
  x: number;
  y: number;
}

const KEY = "dual-pleasure.theme";
const REVEAL_MS = 450;
const light = window.matchMedia("(prefers-color-scheme: light)");
const stillness = window.matchMedia("(prefers-reduced-motion: reduce)");
const listeners = new Set<() => void>();

export function themeChoice(): ThemeChoice {
  const saved = localStorage.getItem(KEY);
  return saved === "light" || saved === "system" ? saved : "dark";
}

function resolved(choice: ThemeChoice): "dark" | "light" {
  return choice === "system" ? (light.matches ? "light" : "dark") : choice;
}

/**
 * Keeps the choice and applies it. Given the point it was chosen at, the new theme fills the
 * window as a circle growing from that point; without one, or where the browser cannot do
 * it, or when the user asked for less motion, the change is instant.
 */
export function setTheme(choice: ThemeChoice, origin?: Origin): void {
  localStorage.setItem(KEY, choice);
  const root = document.documentElement;
  const changes = resolved(choice) !== root.dataset.theme;
  if (!origin || !changes || stillness.matches || typeof document.startViewTransition !== "function") {
    applyTheme();
    return;
  }
  const radius = Math.hypot(Math.max(origin.x, window.innerWidth - origin.x), Math.max(origin.y, window.innerHeight - origin.y));
  root.classList.add("theme-reveal");
  const transition = document.startViewTransition(() => applyTheme());
  transition.ready
    .then(() => {
      root.animate(
        { clipPath: [`circle(0px at ${origin.x}px ${origin.y}px)`, `circle(${radius}px at ${origin.x}px ${origin.y}px)`] },
        { duration: REVEAL_MS, easing: "cubic-bezier(0.22, 0.8, 0.24, 1)", pseudoElement: "::view-transition-new(root)" },
      );
    })
    .catch(() => {});
  void transition.finished.catch(() => {}).then(() => root.classList.remove("theme-reveal"));
}

/** The middle of an element, as the point a theme change starts from. */
export function originOf(el: Element): Origin {
  const r = el.getBoundingClientRect();
  return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
}

export function onThemeChange(f: () => void): () => void {
  listeners.add(f);
  return () => listeners.delete(f);
}

export function applyTheme(): void {
  document.documentElement.dataset.theme = resolved(themeChoice());
  for (const f of listeners) f();
}

light.addEventListener("change", () => {
  if (themeChoice() === "system") applyTheme();
});
