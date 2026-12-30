// What Clips and Screenshots share while the app runs: their last lists, the pictures made for them, which ones are black, the
// watch for a new file, and the file a press on the pill asks for.
import { invoke } from "@tauri-apps/api/core";
import { goto } from "$app/navigation";
import { onPhone } from "$lib/phone";
import { kindOf } from "./clips-logic";
import type { Clip } from "./library";

export const saved = <T,>(key: string, none: T): T => { try { return JSON.parse(localStorage.getItem(key) ?? "null") ?? none; } catch { return none; } };
export const keep = (key: string, v: unknown) => { try { localStorage.setItem(key, JSON.stringify(v)); } catch { /* full: made again next time */ } };

/** The last list of each kind, so coming back shows it at once and reads it again quietly. */
export const lists: Partial<Record<"clips" | "shots", Clip[]>> = {};
export const made = $state<Record<string, string>>({}); // key -> saved preview, filled as the background work finishes

const LOOKED = "lifeos.clips.looked"; // a new name when a rule for the pictures is new, so each one is looked at once more
export const looked = $state<Record<string, 0 | 1>>(saved(LOOKED, {})); // key -> 1 when it is black at every moment, 0 when its picture is fine
const guess = new Set<string>(); // for this window only: the laptop may make a better picture, or the file may come back from OneDrive
let later: ReturnType<typeof setTimeout> | undefined;
export function look(key: string, black: boolean, sure = true) {
  looked[key] = black ? 1 : 0;
  if (sure) guess.delete(key); else guess.add(key);
  later ??= setTimeout(() => { later = undefined; keep(LOOKED, Object.fromEntries(Object.entries(looked).filter(([k]) => !guess.has(k)))); }, 500);
}
/** A renamed file has a new key: what is known of its picture goes along. */
export function moveLook(from: string, to: string, thumb: string) {
  if (made[from]) made[to] = thumb;
  if (from in looked) look(to, looked[from] === 1, !guess.has(from));
}

/** Calls `load` after a key pressed while the page shows has saved a file: PC > Settings > Capture says when. Returns a stop function. */
export function onCapture(load: () => unknown) {
  let seen: number | undefined;
  const t = setInterval(() => document.hidden || invoke<number>("capture_last").then((at) => { if (seen !== undefined && at !== seen) load(); seen = at; }, () => {}), 2000);
  return () => clearInterval(t);
}

const TAB = { clips: "/photos/clips", shots: "/photos/screenshots" };
let waiting = "";
/** The file a press on the pill asks for, once. One of the other kind waits here while its tab opens. */
export async function fromPill(kind: "clips" | "shots") {
  if (onPhone()) return ""; // the pill is the laptop's
  const path = waiting || (await invoke<string | null>("clip_to_open").catch(() => null)) || "";
  waiting = "";
  if (!path || kindOf(path) === kind) return path;
  waiting = path;
  goto(TAB[kindOf(path)], { replaceState: true });
  return "";
}
