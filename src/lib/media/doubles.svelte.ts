// Double photos (src-tauri/src/doubles), only on the laptop: the answers, and what a clean leaves behind in the lists that the app keeps.
import { invoke } from "@tauri-apps/api/core";
import { onPhone } from "$lib/phone";
import type { FaceState } from "$lib/people/people-logic";
import { split } from "$lib/shell/split.svelte";
import { heldPhotos } from "./library";
import type { List, Part, Pick } from "./doubles-logic";
import { momentsOf } from "./burst-logic";

/** `review.trial` is for the app test, whose pages come over the link too: only a test build answers it. */
export const here = !onPhone() || localStorage.getItem("review.trial") === "1";

/** It says how far it is like the finder of faces, and has one step more. */
export type Work = Omit<FaceState, "step"> & { step: FaceState["step"] | "sort" };
export type Cleaned = { kept: string[]; added: [string, string][]; n: number; stayed: number };
export const doublesState = () => invoke<Work>("doubles_state");
export const doublesHold = (on: boolean) => invoke<void>("doubles_hold", { on });
export const doublesList = () => invoke<List>("doubles_list");
export const doublesKeep = (keys: string[], undo: boolean) => invoke<void>("doubles_keep", { keys, undo });
export const doublesClean = (picks: Pick[], part: Part) => invoke<Cleaned>("doubles_clean", { picks, part });

/** The app keeps the photos between two visits, and the page beside this one may show them. */
export function changed() {
  delete heldPhotos.list;
  if (split.on) window.dispatchEvent(new Event("focus"));
}
/** Undo of a clean. */
export async function doublesBack(d: Cleaned) {
  const stay = await invoke<number>("doubles_back", { kept: d.kept, added: d.added }).finally(changed);
  if (stay) throw `${stay} of ${d.kept.length} could not go back. They are still in the bin.`;
}

// ---- The line on Photos ----
const COUNT = "lifeos.doubles.count", SEEN = "lifeos.doubles.seen";
const read = (key: string): [number, number, number] => { try { const l = JSON.parse(localStorage.getItem(key) ?? ""); return [+l[0] || 0, +l[1] || 0, +l[2] || 0]; } catch { return [0, 0, 0]; } };
/** `n` copies can go, `size` bytes, as it was the last time: so the line stands there at once and nothing moves. `groups`: all there are, also those he picks from himself.
    `seen`: how many there were when he looked at them. */
export const count = $state({ n: read(COUNT)[0], size: read(COUNT)[1], groups: read(COUNT)[2], seen: read(SEEN)[0] });
let asked = false;
/** Counts once in each start, for the next visit, or at once when nothing stood there yet. */
export async function countAgain() {
  if (!here || asked) return;
  asked = true;
  const l = await invoke<[number, number, number] | null>("doubles_count").catch(() => null);
  if (!l) return;
  localStorage.setItem(COUNT, JSON.stringify(l));
  if (!count.n && !count.groups) Object.assign(count, { n: l[0], size: l[1], groups: l[2] });
}
/** He looks at the page: the line on Photos goes until there are more. */
export function saw(n: number, size: number, groups: number) {
  Object.assign(count, { n, size, groups, seen: n });
  localStorage.setItem(COUNT, JSON.stringify([n, size, groups]));
  localStorage.setItem(SEEN, JSON.stringify([n, 0]));
}

// ---- Shots of one moment, one tile on the wall ----
/** Kept between two visits. Empty on a phone and until the finder has looked. */
class Moments {
  of = $state.raw(new Map<string, string>());
  read = async () => { if (here) await invoke<string[][]>("doubles_moments").then((l) => (this.of = momentsOf(l)), () => {}); };
}
export const moments = new Moments();
