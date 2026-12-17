import { engine } from "./api/engine";
import { mountShell } from "./app/shell";
import { store } from "./app/state";

async function start(): Promise<void> {
  mountShell(document.getElementById("app")!);
  await engine.onControllers((list) => store.setControllers(list));
  store.setControllers(await engine.listControllers());
  store.startTelemetry();
}

void start();
