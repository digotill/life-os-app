// Which country the laptop is in (here.rs): Travel says it, the bell tells when it is another one, and Settings has the switch.
import { invoke } from "@tauri-apps/api/core";
import { prefs, setPref } from "$lib/prefs.svelte";

/** `was`: the country before, until it was seen that it changed. `off`: Windows gives no position to apps. `late`: it did not answer. */
export type Here = { code: string; country: string; town: string; lat: number; lon: number; by: "position" | "clock"; was: string; off: boolean; late: boolean };

/** `now` is null until the first answer. `looks`: Windows is being asked, which can take some seconds. */
export const here = $state<{ now: Here | null; looks: boolean }>({ now: null, looks: false });
let asked = 0;
export async function lookHere() {
  const mine = ++asked;
  here.looks = true;
  try { const h = await invoke<Here>("here_now"); if (mine === asked) here.now = h; } catch { /* the line stays away */ } finally { if (mine === asked) here.looks = false; }
}
/** The change is known now: it is not told again. */
export async function seenHere() {
  if (!here.now) return;
  await invoke("here_seen", { code: here.now.code });
  here.now.was = "";
}
export async function mayLook(on: boolean) {
  await setPref("position", on);
  await lookHere();
}
export const toWindows = () => invoke("here_windows");
/** The switch is on, and Windows says no. */
export const shutOut = () => prefs.position && !!here.now?.off;
