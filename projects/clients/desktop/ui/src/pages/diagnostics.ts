import type { ControllerInfo, Telemetry } from "../api/types";
import { store } from "../app/state";
import { h } from "../ui/dom";
import { note, section } from "../ui/fields";
import { kindName } from "../ui/format";

function signal(label: string, signed = false) {
  const marker = h("span");
  const value = h("output", null, "—");
  const el = h("div", { class: "signal" }, label,
    h("div", { class: "signal-track" }, marker), value);
  return {
    el,
    set(n?: number) {
      value.textContent = n === undefined ? "—" : String(n);
      marker.hidden = n === undefined;
      marker.style.left = `${signed ? ((n ?? 0) + 32768) / 655.35 : (n ?? 0) / 2.55}%`;
    },
  };
}

export function renderDiagnostics(el: HTMLElement, info: ControllerInfo) {
  const raw = [signal("L2"), signal("Right X"), signal("Right Y")];
  const sent = [signal("LT"), signal("Right X", true), signal("Right Y", true)];
  const peaks = h("strong");
  const result = h("p", { class: "test-result" });
  const visibility = h("div");
  el.append(
    note("Leave the right stick alone. Slowly squeeze L2 all the way, then release it. Each new pull resets the peaks."),
    h("div", { class: "two-columns" },
      section(kindName[info.kind] + " input", ...raw.map(s => s.el),
        h("small", null, "Stick centre is 127 or 128. Y increases downwards.")),
      section("Xbox 360 output", ...sent.map(s => s.el),
        h("small", null, "Stick centre is 0. Y increases upwards."))),
    section("Right stick during L2", peaks, result),
    visibility,
  );
  const status = () => {
    const c = store.current;
    if (!c) return;
    if (c.emulation.state !== "active" || c.emulation.detail !== "xbox360") {
      visibility.replaceChildren(note("Choose Xbox 360 under Emulation to compare the two signals on Windows."));
    } else if (!c.hidden || c.hiding_problem) {
      visibility.replaceChildren(note(`${c.hiding_problem ?? "Physical controller hiding is unconfirmed"}. Check HidHide in Emulation and restart the game to rule out double input.`, "warn"));
    } else {
      visibility.replaceChildren(note("HidHide confirmed the physical controller is hidden. These readings show what Dual Pleasure sends, before the game processes input."));
    }
  };
  const update = ({ input, xbox }: Telemetry) => {
    raw[0].set(input.left_trigger);
    raw[1].set(input.right_stick.x);
    raw[2].set(input.right_stick.y);
    sent[0].set(xbox?.lt);
    sent[1].set(xbox?.rx);
    sent[2].set(xbox?.ry);
    peaks.textContent = xbox?.samples
      ? `Peak X  ${xbox.peak_rx}   ·   Peak Y  ${xbox.peak_ry}   ·   ${xbox.samples} reports`
      : "Waiting for an Xbox trigger pull";
    result.textContent = !xbox?.samples ? "Peaks stay here until the next pull."
      : xbox.peak_rx || xbox.peak_ry
        ? "The virtual stick moved. Repeat with the stick at rest and check its dead zone under Emulation."
        : "The virtual stick stayed centred. If the camera moved, check for a second input in the game.";
  };
  status();
  if (store.telemetry) update(store.telemetry);
  const stop = store.subscribe(status);
  const frames = store.onTelemetry(update);
  return () => { stop(); frames(); };
}
