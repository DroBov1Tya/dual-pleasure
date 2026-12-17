// Gyroscope and accelerometer: three axes each, drawn as a rolling three-second trace with
// the current values beside it.

import { h } from "../../ui/dom";

const SAMPLES = 180;
const AXES = ["X", "Y", "Z"] as const;

export interface MotionView {
  el: HTMLElement;
  push(values: [number, number, number]): void;
}

export function buildMotion(title: string, range: number, unit: (v: number) => string): MotionView {
  const canvas = h("canvas", { class: "motion-canvas", width: 520, height: 120, "aria-hidden": "true" });
  const values = AXES.map((a) => h("span", { class: `motion-value axis-${a.toLowerCase()}` }, `${a} 0`));
  const el = h("figure", { class: "motion" }, h("figcaption", null, h("span", { class: "motion-title" }, title), h("span", { class: "motion-values" }, ...values)), canvas);
  const history: [number, number, number][] = [];
  const ctx = canvas.getContext("2d")!;

  return {
    el,
    push(v) {
      history.push(v);
      if (history.length > SAMPLES) history.shift();
      v.forEach((n, i) => (values[i].textContent = `${AXES[i]} ${unit(n)}`));
      // Crisp on high-density screens; colours follow the theme.
      const dpr = window.devicePixelRatio || 1;
      const want = Math.round(canvas.clientWidth * dpr);
      if (want > 0 && canvas.width !== want) {
        canvas.width = want;
        canvas.height = Math.round(120 * dpr);
      }
      const css = getComputedStyle(document.documentElement);
      const colors = ["--axis-x", "--axis-y", "--axis-z"].map((v) => css.getPropertyValue(v).trim());
      const { width, height } = canvas;
      ctx.clearRect(0, 0, width, height);
      ctx.lineWidth = dpr;
      ctx.strokeStyle = css.getPropertyValue("--chart-grid").trim();
      ctx.beginPath();
      ctx.moveTo(0, height / 2);
      ctx.lineTo(width, height / 2);
      ctx.stroke();
      for (let axis = 0; axis < 3; axis++) {
        ctx.strokeStyle = colors[axis];
        ctx.lineWidth = 1.75 * dpr;
        ctx.lineJoin = "round";
        ctx.beginPath();
        history.forEach((sample, i) => {
          const x = (i / (SAMPLES - 1)) * width;
          const y = height / 2 - (Math.max(-range, Math.min(range, sample[axis])) / range) * (height / 2 - 4);
          if (i === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        });
        ctx.stroke();
      }
    },
  };
}
