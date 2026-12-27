// How the cards of Notes and Lists move: one that is pinned goes to its new place, those under a card that opens make room, and
// the lower edge of that card runs along. The page has its new layout at once, only transform, opacity and clip-path play, and a
// new press goes on from what is on screen. The wall has `data-still`, so ui/glides.ts leaves all of this alone.
import { spring } from "$lib/projects/motion";

const EASE = "cubic-bezier(0.23, 1, 0.32, 1)", MS = 260; // --ease-out
const inView = (top: number, bottom: number) => bottom > -200 && top < innerHeight + 200;

export type Seen = Map<string, DOMRect>;
const runs = new WeakMap<Element, Animation>();
const parts = (root: HTMLElement | undefined) => root?.querySelectorAll<HTMLElement>("[data-moves]") ?? [];

const known = new WeakSet<Element>();
/** Where every card and heading of the wall is seen now, on its way or not. */
export const seen = (root: HTMLElement | undefined): Seen => new Map([...parts(root)].map((n) => (known.add(n), [n.dataset.moves!, n.getBoundingClientRect()])));

/** After a change: each goes from where it was seen to its new place. One that is new comes in. */
export function go(root: HTMLElement | undefined, was: Seen) {
  if (!was.size) return;
  for (const n of parts(root)) {
    runs.get(n)?.cancel(); runs.delete(n);
    if (!known.has(n)) n.style.contentVisibility = "visible"; // a card just made has only a guess for its height until it is painted
  }
  const now = [...parts(root)].map((n) => [n, n.getBoundingClientRect()] as const);
  for (const [n, to] of now) {
    const from = was.get(n.dataset.moves!);
    if (!from) { if (inView(to.top, to.bottom)) n.animate({ opacity: [0, 1] }, { duration: 200, easing: EASE }); continue; }
    const x = from.left - to.left, y = from.top - to.top;
    if ((Math.abs(x) < 1 && Math.abs(y) < 1) || !(inView(from.top, from.bottom) || inView(to.top, to.bottom))) continue;
    const far = Math.abs(x) > 1; // it changes its column: over the others, on a spring
    const a = n.animate({ transform: [`translate(${x}px, ${y}px)`, "none"], ...(far && { zIndex: ["3", "3"] }) }, far ? spring(260, 0.9) : { duration: MS, easing: EASE });
    runs.set(n, a);
    a.onfinish = () => { if (runs.get(n) === a) runs.delete(n); };
  }
}

type Fold = { at: () => number; stop: () => void };
const folds = new WeakMap<Element, Fold>();
const OUT = 44; // the room of the shadow
/** The card cut at height `h`, with its round lower corners and its shadow at the sides. */
const cut = (w: number, h: number, r: number) => `path("M ${-OUT} ${-OUT} H ${w + OUT} V ${h - r} H ${w} A ${r} ${r} 0 0 1 ${w - r} ${h} H ${r} A ${r} ${r} 0 0 1 0 ${h - r} H ${-OUT} Z")`;

/** How much of a card shows now, also in the middle of a fold. */
export const height = (card: HTMLElement) => folds.get(card)?.at() ?? card.offsetHeight;
/** Runs the lower edge of a card that is laid out `tall` from height `from` to height `to`. */
export function edge(card: HTMLElement, tall: number, from: number, to: number, done: () => void) {
  folds.get(card)?.stop();
  const r = card.getBoundingClientRect();
  if (Math.abs(from - to) < 1 || !inView(r.top, r.bottom)) return done();
  const w = card.offsetWidth, round = parseFloat(getComputedStyle(card).borderTopLeftRadius) || 0, o: KeyframeAnimationOptions = { duration: MS, easing: EASE, fill: "both" };
  const main = card.animate({ clipPath: [cut(w, from, round), cut(w, to, round)] }, o);
  // `visibility` keeps the line with the cut: a plain transform runs on its own thread, a frame ahead.
  const line = card.animate({ transform: [`translateY(${from - tall}px)`, `translateY(${to - tall}px)`], opacity: [1, 1], visibility: ["visible", "visible"] }, { ...o, pseudoElement: "::before" });
  const fold: Fold = {
    at: () => from + (to - from) * (main.effect?.getComputedTiming().progress ?? 1),
    stop: () => { main.cancel(); line.cancel(); if (folds.get(card) === fold) folds.delete(card); },
  };
  folds.set(card, fold);
  main.finished.then(() => { done(); fold.stop(); }, () => {}); // stopped by a new press: that one goes on from here
}
