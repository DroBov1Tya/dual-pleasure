import { defineConfig } from "vite";

// The window's sources live in ui/; Tauri serves the built page from dist/.
export default defineConfig({
  root: "ui",
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: { outDir: "../dist", emptyOutDir: true, target: "es2022" },
});
