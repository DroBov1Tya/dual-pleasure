// Dark or light. Dark is the default; "system" follows the operating system. The choice is
// the window's own and is kept on this machine.

export type ThemeChoice = "dark" | "light" | "system";

const KEY = "dual-pleasure.theme";
const light = window.matchMedia("(prefers-color-scheme: light)");
const listeners = new Set<() => void>();

export function themeChoice(): ThemeChoice {
  const saved = localStorage.getItem(KEY);
  return saved === "light" || saved === "system" ? saved : "dark";
}

export function setTheme(choice: ThemeChoice): void {
  localStorage.setItem(KEY, choice);
  applyTheme();
}

export function onThemeChange(f: () => void): () => void {
  listeners.add(f);
  return () => listeners.delete(f);
}

export function applyTheme(): void {
  const choice = themeChoice();
  const resolved = choice === "system" ? (light.matches ? "light" : "dark") : choice;
  document.documentElement.dataset.theme = resolved;
  for (const f of listeners) f();
}

light.addEventListener("change", () => {
  if (themeChoice() === "system") applyTheme();
});
