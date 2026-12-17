import "@fontsource-variable/inter";

import { engine } from "./api/engine";
import { mountShell } from "./app/shell";
import { store } from "./app/state";
import { applyTheme } from "./app/theme";

async function start(): Promise<void> {
  applyTheme();
  mountShell(document.getElementById("app")!);
  await engine.onControllers((list) => store.setControllers(list));
  store.setControllers(await engine.listControllers());
  store.startTelemetry();
}

void start();
