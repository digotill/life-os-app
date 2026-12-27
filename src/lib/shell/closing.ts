// The window closes: every typed word goes to its file first. Rust asks (src-tauri/src/closing.rs), whatever way it is closed, and
// waits 2.5 s at most. Words that reach no file keep the window open once, and a line says so. The next press closes it. A program in the
// terminal of Jarvis ends with the window, so it asks once as well.
import { tick } from "svelte";
import { goto } from "$app/navigation";
import { close as wake } from "$lib/idle/away.svelte";
import { openEdit, saveAll } from "$lib/mind/autosave";
import { saved } from "$lib/run";
import { dismiss, undo } from "$lib/undo.svelte";
import { living, shows } from "./keep.svelte";
import { anyLoose, running } from "./loose";
import { anywhere, reach, words } from "./typed";

let told = false; // he knows it, and typed nothing since
let warned = -Infinity; // when he was last told that something runs
const AGAIN = 10_000; // a press on X after that is a new one, and asks anew
let asked: Promise<boolean> | undefined;

/** Typed words that nobody saved yet, on any page or in none: a form not sent, a row half edited, a line in the box of Jarvis. */
export const typedAnywhere = () => !!anywhere() || anyLoose() || openEdit((page) => !shows(page)) || living.pages.some((p) => !shows(p) && p.holds(words));

/** Saves all that is typed. False when some of it is in no file and he was not told yet: then the window stays. */
export const mayClose = () => (asked ??= look().finally(() => { asked = undefined; }));

async function look(): Promise<boolean> {
  const field = document.activeElement as HTMLElement | null;
  field?.blur(); // many fields save when they are left
  // Nothing here may wait for a frame or a timer: the window is hidden by now, and Windows slows both down.
  const kept = await saveAll(true).catch(() => false), wrote = await saved();
  await tick();
  const form = anywhere(), page = living.pages.find((p) => !shows(p) && p.holds(words));
  if (told || (kept && wrote && !form && !page && !anyLoose())) {
    const name = running();
    if (!name || performance.now() - warned < AGAIN) return true;
    warned = performance.now();
    wake();
    if (undo.key) dismiss();
    undo.problem = `${name} still runs in Jarvis. Press X again to end it and close.`;
    return false;
  }
  told = true;
  addEventListener("input", () => { told = false; }, { once: true, capture: true });
  wake();
  if (undo.key) dismiss(); // its bar would hide the line
  undo.problem = "Something is not saved yet. Press X again to close anyway.";
  if (form) { reach(form); form.scrollIntoView({ block: "center" }); } // clear of the line at the bottom
  else if (page) goto(page.id.replace(/\/\[.*?\]+/g, "")); // its field is there as it was left
  else if (field?.isConnected) field.focus();
  return false;
}
