// An error that nobody caught goes to `crash.log` of the laptop (src-tauri/src/crash.rs), where the words it quotes are left out.
// Each one once, twenty in a run at most. On a phone nothing is sent.
import { invoke } from "@tauri-apps/api/core";

const MOST = 20;
const told = new Set<string>();

/** What an error says, and where it began: the first place in its stack. Something thrown that is no error says so itself. */
export function wordsOf(e: unknown): { what: string; at: string } {
  const is = e as { name?: unknown; message?: unknown; stack?: unknown } | null | undefined;
  const plain = typeof e !== "object" || !e;
  const what = plain ? String(e) : `${String(is?.name ?? "Error")}: ${String(is?.message ?? "")}`;
  return { what: what.slice(0, 1000), at: String(plain ? "" : is?.stack ?? "").match(/[^\s/()]+:\d+:\d+/)?.[0] ?? "" };
}

/** The browser says this one itself when a size changes twice in one frame. Nothing is broken then. */
const calm = (what: string) => what.includes("ResizeObserver loop");

export function tellError(e: unknown, at = "") {
  try {
    const w = wordsOf(e), key = w.what + w.at;
    if (told.size >= MOST || told.has(key) || calm(w.what)) return;
    told.add(key);
    // Straight to Rust and without a word when it fails: an error about an error helps nobody.
    void invoke("page_error", { what: w.what, at: w.at || at }).catch(() => {});
  } catch { /* the page goes on */ }
}

/** Before the first page is built. Not on a phone. */
export function watchErrors() {
  watching = true;
  addEventListener("error", (e) => tellError(e.error ?? e.message, e.filename ? `${e.filename}:${e.lineno}:${e.colno}` : ""));
  addEventListener("unhandledrejection", (e) => tellError(e.reason));
}
let watching = false;
/** The page that is open, by its route, so a run that ends hard says where it was. */
export function atPage(route: string | null | undefined) { if (watching && route) void invoke("page_here", { page: route }).catch(() => {}); }
/** An error that SvelteKit caught while a page loaded. */
export function caught(e: unknown) { if (watching) tellError(e); }
