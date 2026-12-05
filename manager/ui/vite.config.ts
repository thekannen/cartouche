import { defineConfig } from "vite";

// The dev server is for `tauri dev` only and listens on this computer alone.
export default defineConfig({
  clearScreen: false,
  server: { host: "127.0.0.1", port: 5173, strictPort: true },
  build: { outDir: "dist", target: "es2021", emptyOutDir: true },
});
