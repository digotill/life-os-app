// The terminal on the Jarvis page (src-tauri/src/term.rs). It lives here, so another page or the chat loses nothing of it. This file alone
// calls its commands, and the key that lets one type into it never leaves it: only the Jarvis page takes this file in (tests/term.test.mjs).
import { Channel, invoke } from "@tauri-apps/api/core";
import type { Terminal } from "@xterm/xterm";
import type { FitAddon } from "@xterm/addon-fit";
import { swap } from "$lib/motion";
import { inDialog } from "$lib/idle/dialogs";
import { prefs, setPref } from "$lib/prefs.svelte";
import { runs } from "$lib/shell/loose";
import { undo } from "$lib/undo.svelte";
import { codeFolders, inOrder, keyDoes, nameOf, short, type App } from "./term-logic";

/** `show`: it takes the page of Jarvis. `on`: a program runs. `was`: the screen of one stands there, also after its end. */
export const term = $state({ show: false, app: "claude" as App, folder: "", on: false, was: false, starting: false, problem: "" });
runs.add(() => (term.on ? nameOf(term.app) : ""));

export const enter = () => swap(() => { term.show = true; }, "fade");
/** Back to the chat. What runs goes on. */
export const leave = () => swap(() => { term.show = false; if (!term.on) { term.problem = ""; clear(); } }, "fade");
export const apps = () => invoke<Record<App, boolean>>("term_apps");

/** The folder picker of Windows, right here. Gives a folder that both programs may work in, and keeps it on the list in Settings. Nothing when
    he closed the picker, or when the folder can't be used: then `problem` says why. */
export async function pick(): Promise<string | undefined> {
  term.problem = "";
  try {
    const f = await inDialog(invoke<string | null>("make_folder_pick"));
    if (!f) return;
    if (!codeFolders([f]).length) throw "That folder can't be used, because 01_Personal is kept private. Pick a folder outside it.";
    if (!prefs.makeFolders.includes(f)) await setPref("makeFolders", [...prefs.makeFolders, f].slice(-MANY));
    return f;
  } catch (e) { term.problem = String(e); }
}
/** Folders on that list, as in src-tauri/src/make/open.rs. The oldest gives way. */
const MANY = 12;

let screen: Terminal | undefined, fit: FitAddon | undefined, host: HTMLElement | undefined;
let key = "", turn = 0;
function clear() { term.was = false; screen?.dispose(); host?.remove(); screen = fit = host = undefined; }

/** The screen, built when the first one opens: nobody else waits for its code. Its colours are the dark ones in every look, because
    both programs draw for a dark ground as they come. */
async function build() {
  const [{ Terminal }, { FitAddon }] = await Promise.all([import("@xterm/xterm"), import("@xterm/addon-fit"), import("@xterm/xterm/css/xterm.css")]);
  clear();
  host = document.createElement("div");
  host.style.height = "100%";
  const css = getComputedStyle(document.querySelector(".termpane") ?? document.documentElement), c = (n: string) => css.getPropertyValue(n).trim();
  screen = new Terminal({
    fontFamily: '"Cascadia Mono", Consolas, monospace', fontSize: 14, lineHeight: 1.15, cursorBlink: true, scrollback: 5000, minimumContrastRatio: 4.5,
    theme: { background: css.backgroundColor, foreground: css.color, cursor: css.color, cursorAccent: css.backgroundColor, selectionBackground: c("--term-pick"),
      black: c("--card-2"), red: c("--bad"), green: c("--good"), yellow: c("--warn"), blue: c("--ring-4"), magenta: c("--ring-6"), cyan: c("--updates"), white: c("--ink"),
      brightBlack: c("--ink-soft"), brightRed: c("--bad"), brightGreen: c("--good"), brightYellow: c("--warn"), brightBlue: c("--ring-4"), brightMagenta: c("--ring-6"), brightCyan: c("--updates"), brightWhite: c("--ink"),
    },
    linkHandler: { activate: (e, url) => { if (e.ctrlKey) invoke("open_link", { url }).catch((x) => (term.problem = String(x))); } }, // Rust opens http and https alone
  });
  screen.loadAddon((fit = new FitAddon()));
  screen.attachCustomKeyEventHandler((e) => {
    const does = keyDoes(e, !!screen?.hasSelection());
    if (does === "own") return true;
    if (e.type === "keydown") {
      if (does === "copy") { e.preventDefault(); copy(); }
      if (does === "line") { e.preventDefault(); write("\n"); }
      if (does === "out") { e.preventDefault(); document.querySelector<HTMLElement>(".term .back")?.focus(); }
    } else if (does === "line") e.preventDefault(); // its keypress would send Enter too
    return false;
  });
  screen.onData((t) => write(t));
  screen.onResize(({ cols, rows }) => { if (key) invoke("term_size", { key, cols, rows }).catch(() => {}); });
}

function copy() {
  const text = screen?.getSelection();
  if (text) navigator.clipboard.writeText(text).then(() => screen?.clearSelection(), () => (undo.problem = "Nothing was copied"));
}
/** The right button, as in the terminal of Windows: it copies what is picked, else it pastes. */
export function right(e: MouseEvent) {
  e.preventDefault();
  if (screen?.hasSelection()) copy();
  else navigator.clipboard.readText().then((t) => screen?.paste(t), () => (undo.problem = "Press Ctrl + V to paste"));
}

let send = inOrder(async () => {});
const write = (text: string) => { if (term.on) send(text); };

/** Puts the screen in its place on the page and keeps it as large as that. */
export function stands(node: HTMLElement) {
  let last: HTMLElement | undefined;
  const put = () => {
    if (host && host !== last) { last = host; node.append(host); if (screen && !screen.element) { screen.open(host); screen.textarea?.setAttribute("data-plain", ""); } }
    if (host && node.clientWidth && node.clientHeight) fit?.fit(); // hidden behind another page it keeps its size
  };
  let due = 0;
  const seen = new ResizeObserver(() => { cancelAnimationFrame(due); due = requestAnimationFrame(put); });
  seen.observe(node);
  put();
  if (term.on) screen?.focus();
  return { destroy: () => { seen.disconnect(); cancelAnimationFrame(due); if (host && host.parentElement === node) host.remove(); } };
}

export async function start(app: App, folder: string, again = false) {
  if (term.starting || term.on) return;
  term.starting = true;
  term.problem = "";
  const mine = ++turn;
  let over = false;
  try {
    await build();
    Object.assign(term, { app, folder, was: true });
    await new Promise((r) => { requestAnimationFrame(r); setTimeout(r, 60); }); // its place on the page is there now
    const out = new Channel<ArrayBuffer | number[]>((m) => {
      if (mine !== turn) return;
      const bytes = new Uint8Array(m);
      if (bytes.length) return screen?.write(bytes);
      over = true;
      term.on = false;
      key = "";
    });
    const { cols, rows } = screen!;
    const got = await invoke<string>("term_open", { app, folder, again, cols, rows, out });
    if (!over) {
      key = got;
      send = inOrder((text) => invoke("term_write", { key: got, text }));
      term.on = true;
      if (screen!.cols !== cols || screen!.rows !== rows) invoke("term_size", { key, cols: screen!.cols, rows: screen!.rows }).catch(() => {});
      screen!.focus();
    }
  } catch (e) { turn++; clear(); term.problem = String(e); }
  term.starting = false;
}

/** Ends the program, with all that it runs. */
export const end = () => invoke("term_end", { key }).catch((e) => { term.problem = String(e); });
