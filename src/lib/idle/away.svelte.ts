// Watches for use and opens the idle screen after some minutes without any. A click or a tap ends it and does nothing else;
// keys, the wheel, a move of the mouse and coming back to the window leave it as it is.
// Import it before anything else that listens on the window: its capture listeners must be the first ones.
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { prefs } from "$lib/prefs.svelte";
import { focus, music } from "$lib/focus.svelte";
import { player } from "$lib/media/own.svelte";
import { busy } from "$lib/mind/jarvis.svelte";
import { unsaved } from "$lib/shell/typed";
import { dialogs } from "./dialogs";
import { onPhone } from "$lib/phone";
import type { CaptureState } from "$lib/pc/capture-logic";
import { STEP, Wait, endsIt, heldBy } from "./idle-logic";

/** `times`: how often it has opened. `screens`: the one that is open and one that still lets the page through again, by those numbers.
    `left`: the screen is dark or locked (away.rs), so nobody can see anything: none opens. */
export const idle = $state({ open: false, times: 0, screens: [] as number[], first: "", left: false });
/** The point of the window that ended it last, if a press did. */
export const spotted: { at?: { x: number; y: number } } = {};
let rest = () => {};
/** Asks to be told when the rest of a screen that ends has to go at once. */
export const onNext = (go: () => void) => { rest = go; };

function read(key: string) { try { return localStorage.getItem(key); } catch { return null; } }
/** The wait in ms. localStorage `idle.ms` stands in for it in tests. */
const waits = () => Number(read("idle.ms")) || prefs.idleMinutes * 60_000;

/** What can be seen without asking the background process. */
const look = () => heldBy({
  on: prefs.idle,
  seen: document.visibilityState === "visible" && !idle.left && document.hasFocus(),
  playing: [...document.querySelectorAll<HTMLMediaElement>("video, audio")].some((v) => !v.paused && !v.ended),
  trailer: !!document.querySelector("iframe:not([aria-hidden])"),
  picture: !!document.querySelector(":is(body, .layers) > :is(.reader, .view, .pf), [data-watched]"), // a manga, a photo or a clip over the whole window, a recipe that is being cooked
  dialog: dialogs.open > 0 || file || !!document.querySelector("dialog[open]"),
  form: !!unsaved(FORMS),
  jarvis: busy(),
  music: music.playing || player.playing, focus: focus.running,
  talking: false, recording: false,
});
/** Some of the window shows. The web view does not know when another window covers it, Windows does (away.rs). */
const shows = () => invoke<boolean>("window_seen").catch(() => true);
/** The microphone of Jarvis is in this window, dictation and screen recording live in the background process. What the laptop records does not keep a phone awake. */
const elsewhere = async () => {
  if (onPhone()) return false;
  const [shown, talking, capture] = await Promise.all([shows(), invoke<boolean>("dictation_recording").catch(() => false), invoke<CaptureState>("capture_state").catch(() => null)]);
  return !shown || !!talking || !!capture?.state?.recording;
};

/** Every form with typed words: the page's own, one in a panel over it, and the to-do line in the bar. Notes and the journal save themselves. */
const FORMS = ':is(form, [role=dialog]):not([role=search]) :is(input:not([type]), input[type="text"], textarea)';
let file = false; // the browser's own file dialog is open
const wait = new Wait(performance.now());
const use = () => wait.use(performance.now());
/** He is at the window, whatever Windows said last. */
const here = () => { use(); idle.left = false; };

let spot: { x: number; y: number } | undefined; // where the pointer rests
let gone = 0; // when the screen ended: the rest of that press is still to come

/** `first`: the scene that plays, by its name. Without one they come in their mixed order. */
export function open(first = "") {
  if (idle.open) return;
  idle.first = first;
  rest();
  idle.screens.push(++idle.times);
  idle.open = true;
  if (!onPhone()) invoke("private_shut").catch(() => {}); // what is behind the PIN locks with it (private.rs)
  if (!onPhone()) invoke("pet_scene", { on: true }).catch(() => {}); // the cat rests, so the scene runs smoothly
}
export function close(at?: { x: number; y: number }) {
  if (!idle.open) return;
  spotted.at = at;
  idle.open = false;
  if (!onPhone()) invoke("pet_scene", { on: false }).catch(() => {});
  gone = performance.now();
  use();
}

const PRESS = ["pointerdown", "mousedown", "pointerup", "pointercancel", "mouseup", "click", "auxclick", "dblclick", "contextmenu"];
const eat = (e: Event) => { e.stopImmediatePropagation(); if (e.cancelable) e.preventDefault(); };

/** A click or a tap ends it on the way down; the way up and the click that belong to it go nowhere either. The next press is the page's own,
    and what is still left of the scene goes with it. */
function press(e: Event) {
  here();
  if (idle.open) { eat(e); if (endsIt(e as MouseEvent)) { close({ x: (e as MouseEvent).clientX, y: (e as MouseEvent).clientY }); held = true; } return; }
  if (e.type === "pointerdown" && (!held || performance.now() - gone > 60)) { held = false; rest(); return; } // a new press
  if (!held) return;
  eat(e);
  if (e.type === "click" || e.type === "auxclick" || e.type === "contextmenu") held = false;
  else if (e.type === "pointerup" || e.type === "pointercancel") setTimeout(() => (held = false), 60); // a press with no click after it
}
let held = false;

/** Keys and the wheel would reach the page under it. */
function other(e: Event) {
  here();
  if (idle.open) eat(e);
}
function move(e: PointerEvent) {
  if (spot && spot.x === e.screenX && spot.y === e.screenY) return; // the page moved under a resting mouse
  spot = { x: e.screenX, y: e.screenY };
  here();
}

if (typeof window !== "undefined") {
  for (const t of PRESS) window.addEventListener(t, press, { capture: true, passive: false });
  for (const t of ["keydown", "keyup", "keypress"]) window.addEventListener(t, other, { capture: true });
  window.addEventListener("pointermove", move, { capture: true, passive: true });
  window.addEventListener("wheel", other, { capture: true, passive: false }); // the layout has one like it, for Ctrl and the wheel
  // The browser's file dialog: from the click on its field until a file or nothing is picked.
  window.addEventListener("click", (e) => { if ((e.target as Element | null)?.matches?.("input[type=file]")) file = true; }, true);
  for (const t of ["change", "cancel"]) window.addEventListener(t, (e) => { if ((e.target as Element | null)?.matches?.("input[type=file]")) { file = false; use(); } }, true);
  document.addEventListener("visibilitychange", use);
  for (const t of ["focus", "blur"]) window.addEventListener(t, (e) => { if (e.target === window) use(); }); // back in the app the wait begins anew
  // The screen goes dark or on, the laptop is locked or not, or it sleeps.
  if (!onPhone()) getCurrentWindow().listen<boolean>("left", (e) => { idle.left = e.payload; }).catch(() => {});

  let asking = false;
  setInterval(async () => {
    // Covered by another window it goes, so he comes back to the page he left. A dark or locked screen covers nothing: then it waits (away.rs).
    if (idle.open && !asking && !onPhone() && !idle.left && !(await shows()) && !idle.left) { close(); rest(); }
    if (idle.open || asking || !wait.due(performance.now(), waits(), !!look())) return;
    asking = true;
    const held = await elsewhere();
    asking = false;
    if (held || look()) use();
    else if (wait.due(performance.now(), waits(), false)) open(); // a key may have come while it asked
  }, Math.min(STEP, waits() / 4));
}
