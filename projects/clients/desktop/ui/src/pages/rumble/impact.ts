import { store } from "../../app/state";
import { h } from "../../ui/dom";

/** Two peaks from the same time interval, both before the strength control. */
export function impactMonitor() {
  const canvas = h("canvas", { height: 96, "aria-hidden": "true" });
  const input = h("span");
  const output = h("span");
  const el = h("div", { class: "impact-monitor", hidden: true },
    h("div", { class: "impact-legend" }, input, output), canvas);
  const history: [number, number][] = [];
  const ctx = canvas.getContext("2d")!;
  const stop = store.onTelemetry(({ bass_peaks: peaks }) => {
    el.hidden = !peaks;
    if (!peaks) {
      history.length = 0;
      return;
    }
    input.textContent = `Bass  ${Math.round(peaks[0] / 2.55)}%`;
    output.textContent = `After focus  ${Math.round(peaks[1] / 2.55)}%`;
    history.push(peaks);
    if (history.length > 180) history.shift();
    const scale = window.devicePixelRatio || 1;
    const width = Math.round(canvas.clientWidth * scale);
    const height = Math.round(canvas.clientHeight * scale);
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
    }
    ctx.clearRect(0, 0, width, height);
    const styles = getComputedStyle(el);
    const step = width / 180;
    for (const [channel, token] of ["--control", "--accent-text"].entries()) {
      ctx.fillStyle = styles.getPropertyValue(token).trim();
      ctx.globalAlpha = channel === 0 ? 0.45 : 1;
      history.forEach((frame, i) => {
        const h = Math.round(height * frame[channel] / 255);
        ctx.fillRect((180 - history.length + i) * step, height - h, Math.max(1, step - scale * 0.4), h);
      });
    }
  });
  return { el, stop };
}
