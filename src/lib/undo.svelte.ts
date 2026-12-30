// Undo for deletes: a delete that went to the bin offers its key here for 10 seconds.
import { onPhone } from "$lib/phone";
import { invoke } from "@tauri-apps/api/core";
import { waiting } from "$lib/undo-wait";

export const undo = $state({ key: "", keys: [] as string[], what: "", n: 0, /** the `n` that the one field shows itself (shell/Search.svelte): the bar waits */ held: -1, problem: "", verb: "Deleted", back: undefined as undefined | (() => Promise<unknown>) });

const after = waiting();

/** Shows "Deleted <what> · Undo". `key` is the bin key (or keys) the delete returned; none offers nothing. */
export function offer(key: string | string[] | void, what: string) {
  const keys = (Array.isArray(key) ? key : [key]).filter((k): k is string => !!k);
  if (!keys.length) return;
  after.hold();
  undo.verb = "Deleted";
  undo.back = undefined;
  undo.key = keys[0];
  undo.keys = keys;
  undo.what = what.trim() || "Line";
  undo.problem = "";
  undo.n++;
}

/** The same bar for a change that is not in the bin: "<verb> <what> · Undo", and `back` takes it back. `gone` runs when the bar is gone without that. */
export function offerBack(verb: string, what: string, back: () => Promise<unknown>, gone?: () => unknown) {
  after.hold(gone);
  Object.assign(undo, { verb, what, back, key: "back", keys: [], problem: "" });
  undo.n++;
}

/** Passes a delete's bin key on to the Undo bar, and returns it. */
export const binned = (what: string) => <K extends string | string[]>(key: K) => (offer(key, what), key);

/** Puts the last delete back, then lets the page load again (pages reload on focus). */
export async function takeBack() {
  const keys = undo.keys;
  if (!undo.key) return;
  undo.key = "";
  after.drop();
  const fails: string[] = [];
  if (undo.back) await undo.back().catch((e) => fails.push(String(e)));
  // Many go back with one write of the bin's log. A phone may not ask for that: one by one there.
  const stay = keys.length > 20 && !onPhone() ? await invoke<number>("bin_restore_many", { kept: keys }).catch(() => -1) : -1;
  if (stay > 0) fails.push(`${stay} of ${keys.length} could not go back. They are still in the bin.`);
  if (stay < 0) for (const k of keys) await invoke("bin_restore", { kept: k }).catch((e) => fails.push(String(e)));
  window.dispatchEvent(new Event("focus"));
  if (fails.length) undo.problem = fails[0];
}

export function dismiss() { undo.key = ""; after.go(); }
