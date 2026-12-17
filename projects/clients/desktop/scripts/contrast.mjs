// Checks the interface's colour tokens against WCAG 2.1 AA: text 4.5:1 or more on every
// surface it sits on, controls and state indicators 3:1 or more. Reads the tokens straight
// from ui/src/styles/tokens.css, so it checks what ships. Run: node scripts/contrast.mjs

import { readFileSync } from "node:fs";

const css = readFileSync(new URL("../ui/src/styles/tokens.css", import.meta.url), "utf8");

function block(selector) {
  const at = css.indexOf(selector + " {");
  const body = css.slice(css.indexOf("{", at) + 1, css.indexOf("}", at));
  const out = {};
  for (const m of body.matchAll(/(--[\w-]+):\s*([^;]+);/g)) out[m[1]] = m[2].trim();
  return out;
}

const shared = block(":root");
const themes = {
  dark: { ...shared, ...block('[data-theme="dark"]') },
  light: { ...shared, ...block('[data-theme="light"]') },
};

/** "#rrggbb" or "rgb(r g b / a)" to [r, g, b, a]. */
function parse(value) {
  if (value.startsWith("#")) {
    const n = parseInt(value.slice(1), 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255, 1];
  }
  const p = value.match(/[\d.]+/g).map(Number);
  return [p[0], p[1], p[2], p[3] ?? 1];
}

const over = (top, base) => top.slice(0, 3).map((c, i) => c * top[3] + base[i] * (1 - top[3]));
const mix = (a, b, share) => a.map((c, i) => c * share + b[i] * (1 - share));

function luminance(c) {
  const [r, g, b] = c.map((v) => {
    const s = v / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function ratio(a, b) {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

// [foreground, background stack (front to back), minimum]. A stack composites translucent
// tokens over the opaque one behind them.
const TEXT = 4.5;
const UI = 3;
const PAIRS = [
  ["--text", ["--bg"], TEXT],
  ["--text", ["--surface"], TEXT],
  ["--text", ["--surface-raised"], TEXT],
  ["--text", ["--surface-hover"], TEXT],
  ["--text-2", ["--bg"], TEXT],
  ["--text-2", ["--surface"], TEXT],
  ["--text-2", ["--surface-raised"], TEXT],
  ["--text-2", ["--surface-hover"], TEXT],
  ["--text-3", ["--bg"], TEXT],
  ["--text-3", ["--surface"], TEXT],
  ["--text-3", ["--surface-raised"], TEXT],
  ["--on-strong", ["--strong"], TEXT],
  ["--on-accent", ["--accent"], TEXT],
  ["--on-accent", ["--accent-hover"], TEXT],
  ["--accent-text", ["--bg"], TEXT],
  ["--accent-text", ["--surface"], TEXT],
  ["--accent-text", ["--surface-raised"], TEXT],
  ["--accent-text", ["--accent-soft", "--surface"], TEXT],
  ["--text", ["--accent-soft", "--surface"], TEXT],
  ["--text-2", ["--accent-soft", "--surface"], TEXT],
  ["--positive", ["--bg"], TEXT],
  ["--positive", ["--surface"], TEXT],
  ["--positive", ["--surface-raised"], TEXT],
  ["--positive", ["--positive-soft", "--surface-raised"], TEXT],
  ["--positive", ["--positive-soft", "--surface"], TEXT],
  ["--warning", ["--bg"], TEXT],
  ["--warning", ["--surface"], TEXT],
  ["--warning", ["--warning-soft", "--bg"], TEXT],
  ["--warning", ["--surface-raised"], TEXT],
  ["--warning", ["--warning-soft", "--surface-raised"], TEXT],
  ["--text", ["--warning-soft", "--bg"], TEXT],
  ["--warning", ["--warning-soft", "--surface"], TEXT],
  ["--text", ["--warning-soft", "--surface"], TEXT],
  ["--negative", ["--bg"], TEXT],
  ["--negative", ["--surface"], TEXT],
  ["--negative", ["--surface-raised"], TEXT],
  ["--negative", ["--negative-soft", "--surface-raised"], TEXT],
  ["--axis-x", ["--surface"], TEXT],
  ["--axis-y", ["--surface"], TEXT],
  ["--axis-z", ["--surface"], TEXT],
  ["--stage-text", ["--stage"], TEXT],
  ["--stage-text", ["--stage-raised"], TEXT],
  ["--stage-text-2", ["--stage"], TEXT],
  ["--stage-text-2", ["--stage-raised"], TEXT],
  // Controls and state.
  ["--control", ["--bg"], UI],
  ["--control", ["--surface"], UI],
  ["--control", ["--surface-raised"], UI],
  ["--knob", ["--control"], UI],
  ["--knob", ["--accent"], UI],
  ["--accent", ["--bg"], UI],
  ["--accent", ["--surface"], UI],
  ["--accent", ["--surface-raised"], UI],
  ["--accent", ["--track"], UI],
  ["--accent", ["--accent-soft", "--surface"], UI],
  ["--accent-text", ["--surface-hover"], UI],
  ["--strong", ["--surface"], UI],
  ["--strong", ["--bg"], UI],
  ["--positive", ["--surface-hover"], UI],
  ["--negative", ["--track"], UI],
  ["--positive", ["--track"], UI],
  ["--stage-control", ["--stage"], UI],
  ["--stage-control", ["--stage-raised"], UI],
];

/** Light bar colours the window may take its tint from (see app/accent.ts). */
function glows() {
  const out = [[77, 124, 254]];
  for (let r = 0; r <= 255; r += 51)
    for (let g = 0; g <= 255; g += 51)
      for (let b = 0; b <= 255; b += 51) if ((0.2126 * r + 0.7152 * g + 0.0722 * b) / 255 >= 0.08) out.push([r, g, b]);
  return out;
}

let failed = 0;
for (const [name, t] of Object.entries(themes)) {
  console.log(`\n${name}`);
  const color = (token) => parse(t[token]);
  const solid = (stack) => stack.reduceRight((base, token) => (base ? over(color(token), base) : color(token).slice(0, 3)), null);
  for (const [fg, stack, min] of PAIRS) {
    const r = ratio(color(fg).slice(0, 3), solid(stack));
    const ok = r >= min;
    if (!ok) failed++;
    console.log(`  ${ok ? "ok  " : "FAIL"} ${r.toFixed(2).padStart(5)} (min ${min})  ${fg} on ${stack.join(" over ")}`);
  }
  // The summary's text sits on the page tinted by the light bar colour, at most at full
  // glow strength: find the worst case over the colours a pad can show.
  const strength = parseFloat(t["--glow-strength"]) / 100;
  for (const fg of ["--text", "--text-2"]) {
    let worst = Infinity;
    let at = null;
    for (const g of glows()) {
      const r = ratio(color(fg).slice(0, 3), mix(g, color("--bg").slice(0, 3), strength));
      if (r < worst) [worst, at] = [r, g];
    }
    const ok = worst >= TEXT;
    if (!ok) failed++;
    console.log(`  ${ok ? "ok  " : "FAIL"} ${worst.toFixed(2).padStart(5)} (min ${TEXT})  ${fg} on --bg tinted ${t["--glow-strength"]} by rgb(${at})`);
  }
}

console.log(failed ? `\n${failed} pair(s) below AA` : "\nAll pairs meet AA");
process.exit(failed ? 1 : 0);
