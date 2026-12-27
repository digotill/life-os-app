// What the review of new photos holds, for the page, the line in Photos and the menu: the tab is there only while something waits.
// Only on the laptop. A phone gets no answer to any of this (src-tauri/src/link/table.rs).
import { invoke } from "@tauri-apps/api/core";
import { AREAS } from "$lib/nav";
import { visibleAreas } from "$lib/prefs-logic";
import { prefs } from "$lib/prefs.svelte";
import { saving } from "$lib/run";
import { offerBack } from "$lib/undo.svelte";
import { heldPhotos, type Clip, type Preview } from "./library";
import { parts, whatSays, type Better, type Item, type State } from "./review-logic";

export const PAGE = "/photos/review";
export type Old = Clip & { w: number; h: number };
type Went = { n: number; left: string; undo: number };
/** `left`: what did not come back, in words. `again`: another press on Undo tries the rest. */
type Undone = { left: string; again: boolean };

export const review = $state({
  /** Undefined until it was asked, and on a phone. */ now: undefined as State | undefined,
  /** The page shows, so its tab stays, also after the last one. */ here: false,
  problem: "",
  /** Counts what was taken back. */ turns: 0,
  /** Why the last Undo did not bring all. */ left: "",
});
const here = AREAS.some((a) => a.subs.some((s) => s.href === PAGE));
const awake = $derived(!!review.now && (review.now.waiting + review.now.larger > 0 || review.now.going));

/** The pages that do not show: those he switched off, and the review while nothing waits. */
export const offNow = () => (awake || review.here ? prefs.hidden : [...prefs.hidden, PAGE]);
/** The names of the menu as they show now. The tab says how many wait. */
export const areasNow = () => {
  const n = review.now?.waiting ?? 0;
  return visibleAreas(AREAS, offNow()).map((a) => (a.id === "photos" && n ? { ...a, subs: a.subs.map((s) => (s.href === PAGE ? { ...s, n } : s)) } : a));
};

let asked = 0;
/** Asks how it stands. When it was at work as the app was closed, it goes on from here. */
export async function look() {
  if (!here) return;
  const n = ++asked;
  const s = await invoke<State>("review_state").then((s) => ((review.problem = ""), s), (e) => void (review.problem = String(e)));
  if (s && n === asked && JSON.stringify(s) !== JSON.stringify(review.now)) review.now = s;
}
/** Looks once the start is over, when the window is used again, and each second while the zips are read. */
export function followReview() {
  if (!here) return;
  const first = setTimeout(look, 2500), often = setInterval(() => { if (review.now?.going && !document.hidden) look(); }, 1000);
  window.addEventListener("focus", look);
  return () => { clearTimeout(first); clearInterval(often); window.removeEventListener("focus", look); };
}
export async function start() {
  review.problem = "";
  try { await invoke("review_start"); if (review.now) review.now = { ...review.now, going: true, why: "", zip: 0, of: 0, done: 0, all: 0 }; } catch (e) { review.problem = String(e); }
  await look();
}
export const stop = () => invoke("review_stop").then(look, (e) => void (review.problem = String(e)));

export type List = { root: string; small: string; items: Item[] };
export const list = () => invoke<List>("review_list");
export const have = () => invoke<Clip[]>("review_have");
export const twinOf = (rel: string) => invoke<Old>("review_twin", { rel });
export const small = (rel: string, full: boolean) => invoke<Preview>("review_small", { rel, full });

// ---- Keep, delete, hide: each press has its Undo. After one, the press before it is offered, so he can go back step by step ----
type Press = { verb: string; what: string; undo: number[] };
const past: Press[] = [];
function offer(rest = false) {
  const p = past.at(-1);
  if (p) offerBack(rest ? "Not all is back of" : p.verb, p.what, back);
}
/** Takes the last press back. The page reads its list again after it (`turns`). One that did not come whole is offered again. */
export async function back() {
  const p = past.pop(), at = past.length;
  if (!p) return;
  delete heldPhotos.list;
  let left = "";
  review.left = "";
  try {
    while (p.undo.length && !left) {
      const r = await invoke<Undone>("review_undo", { undo: p.undo.at(-1) });
      left = r.left;
      if (!r.again) p.undo.pop();
    }
    if (p.undo.length) past.splice(at, 0, p);
  } finally { review.turns++; await look(); offer(p.undo.length > 0); }
  review.left = left; // the page says it
  if (left && !p.undo.length) throw left; // else the bar offers the rest, and an error in it would still stand there after the next press
}
export const canGoBack = () => past.length > 0;

/** Better ones that take the place of his: how far it is, and how many of the last run were not surely the same. It goes on while another page shows. */
export const swap = $state({ going: false, stop: false, done: 0, all: 0, doubt: 0 });
/** How many can take the place of his, with the bytes of the old ones and of the new ones. */
export const better = () => invoke<[number, number, number]>("review_better").then(([n, before, after]): Better => ({ n, before, after }));
type Swapped = Went & { doubt: number };
const swapThem = (rels: string[], seen: boolean) => saving(invoke<Swapped>("review_replace", { rels, seen }));
/** The better one takes the place of his. `seen`: he looked at both, so nothing is compared again. */
export async function replace(i: Item, seen: boolean) {
  const r = await swapThem([i.rel], seen);
  done("Replaced", whatSays([i]), [r]);
  if (r.doubt) throw seen ? "That one could not take the place of yours. It waits in Review." : "That one is not surely the same as yours. It waits in Review now.";
}
/** All of them, a few at a time, so he sees how far it is and can stop. One Undo brings all of it back. */
export async function replaceAll(l: Item[]) {
  if (swap.going) return;
  Object.assign(swap, { going: true, stop: false, done: 0, all: l.length, doubt: 0 });
  const went: Swapped[] = [];
  let err = "";
  try {
    for (const some of parts(l.map((i) => i.rel), 24)) {
      if (swap.stop) break;
      const r = await swapThem(some, false);
      went.push(r);
      swap.done += some.length; swap.doubt += r.doubt;
    }
  } catch (e) { err = String(e); }
  swap.going = false;
  const n = went.reduce((n, r) => n + r.n, 0), stayed = new Set(went.map((r) => r.left).filter(Boolean));
  try { done("Replaced", whatSays(l.slice(0, n)), went.map((r) => ({ ...r, left: "" }))); } finally { review.turns++; await look(); }
  err ||= [...stayed].slice(0, 3).join(" ");
  if (err) throw err;
}

const done = (verb: string, what: string, went: Went[]) => {
  review.left = "";
  delete heldPhotos.list; // Photos reads its files again
  const undo = went.filter((w) => w.n).map((w) => w.undo);
  if (undo.length) { past.push({ verb, what, undo }); offer(); }
  const left = went.map((w) => w.left).filter(Boolean).join(" ");
  if (left) throw left;
};
const keepThem = (rels: string[], album = "") => invoke<Went>("review_keep", { rels, album });
const deleteThem = (rels: string[]) => invoke<Went>("review_delete", { rels });
/** Moves things out of the review, `what` in words. Throws in words when some stayed. */
export async function act(how: "keep" | "delete" | "hide", rels: string[], what: string, album = "") {
  if (how === "keep") done(album ? `Kept in ${album}` : "Kept", what, [await keepThem(rels, album)]);
  else if (how === "delete") done("Deleted", what, [await deleteThem(rels)]);
  else done("Hidden", what, [await invoke<Went>("review_hide", { rels })]);
}
/** Keeps one of a pile and deletes the others, as one press. */
export async function keepOnly(rel: string, others: string[]) {
  const kept = await keepThem([rel]);
  const went = kept.left ? [kept] : [kept, await deleteThem(others).catch((e): Went => ({ n: 0, left: String(e), undo: 0 }))];
  done("Kept one of", `${others.length + 1} shots`, went);
}
