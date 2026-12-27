import type { ClientInit } from "@sveltejs/kit";

// In a plain browser (`npm run dev`) there is no Tauri: answer every command with sample data.
// Never in a build, except the one made to measure page changes (VITE_MOCK=1, scripts/e2e/pages.mjs).
// A build without Tauri is a paired phone: its commands go to the laptop.
export const init: ClientInit = async () => {
  if ("__TAURI_INTERNALS__" in window) return;
  if (import.meta.env.DEV || import.meta.env.VITE_MOCK) (await import("$lib/dev/mock")).install();
  else await (await import("$lib/link/door")).install();
  if (import.meta.env.VITE_DEMO) (await import("$lib/dev/demo")).install(); // the demo of the website, scripts/demo.mjs
};
