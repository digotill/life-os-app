// What the terminal on the Jarvis page decides without a screen, so tests/term.test.mjs can ask it.
export type App = "claude" | "opencode";
export const APPS: { id: App; name: string }[] = [{ id: "claude", name: "Claude Code" }, { id: "opencode", name: "OpenCode" }];
export const nameOf = (app: App) => APPS.find((a) => a.id === app)!.name;

/** The chosen folders a terminal may open in: src-tauri/src/term.rs refuses the others. */
export const codeFolders = (all: string[]) => all.filter((f) => !f.split(/[\\/]/).some((p) => p.toLowerCase() === "01_personal"));
export const short = (folder: string) => folder.split(/[\\/]/).filter(Boolean).at(-1) ?? folder;

type Key = Pick<KeyboardEvent, "type" | "key" | "ctrlKey" | "shiftKey" | "altKey" | "metaKey">;
/** What a key does here in place of what xterm would send. "own": xterm does it. "paste": the browser pastes, and xterm hears that.
    A new line is Ctrl+J, which both programs take in every terminal. F6 leaves the terminal: Tab goes to the program. */
export function keyDoes(e: Key, picked: boolean): "own" | "copy" | "paste" | "line" | "out" {
  const k = e.key.toLowerCase(), ctrl = e.ctrlKey && !e.altKey && !e.metaKey;
  if (ctrl && k === "c" && (picked || e.shiftKey)) return "copy";
  if (ctrl && k === "v") return "paste";
  if (k === "enter" && e.shiftKey && !e.ctrlKey && !e.altKey) return "line";
  if (k === "f6" && !ctrl && !e.shiftKey && !e.altKey) return "out";
  return "own";
}

/** Sends what is typed one after the other: two commands at once could pass each other on the way. What comes meanwhile goes with the next. */
export function inOrder(send: (text: string) => Promise<unknown>): (text: string) => void {
  let line = "", going = false;
  return async (text) => {
    line += text;
    if (going) return;
    going = true;
    try { while (line) { const now = line; line = ""; await send(now); } } catch { line = ""; } // it has ended, and its end is told on its own
    going = false;
  };
}
