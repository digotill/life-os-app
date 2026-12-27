import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";
import hoverGate from "./scripts/hover-gate.mjs";
import toolFrame from "./scripts/dev/tool-frame.mjs";
import { anywhere } from "./scripts/demo.mjs";
// @ts-expect-error type error without @types/node package
import process from "node:process";
// @ts-expect-error the same
import { fileURLToPath } from "node:url";
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [toolFrame(), ...(process.env.VITE_DEMO ? [anywhere()] : []), sveltekit()], // the first only in the page server
  resolve: { alias: [{ find: /^@tauri-apps\/api\/core$/, replacement: fileURLToPath(new URL("./src/lib/ipc.ts", import.meta.url)) }] }, // every answer from Rust waits while a page moves in
  css: { postcss: { plugins: [hoverGate] } }, // no hover look sticks on a touch screen

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || "127.0.0.1",
    fs: { allow: ["tests/sample"] }, // the browser mock plays the sample library from here
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: ["**/src-tauri/**"],
    },
  },
}));
