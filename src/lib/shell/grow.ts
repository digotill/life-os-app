// A card grows into the page it opens, and Back folds the page into the same card. Every swap() asks here first.
// To use it: put data-grow="<id>" on the box of a card that opens something, an id only that box has on its page. That is all.
// A picture, such as a cover, flies as itself: put the same data-grow on the picture here and on the big one on its page,
// with no text inside (the letter of a paper cover is part of the picture) and the same shape in both. A copy of it flies over the
// pages on a spring, and a Back on the way turns it round. The lines beside the big one come in one after the other: put data-line
// on the box around them. Anything else grows as an empty card (.growplate) under the page, so no text is ever stretched.
// No card pressed, no such box on the other page, or a page slow to build: the swap plays as it always did.

// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { boxOf, windowSize } from "./half-place.ts";
// @ts-expect-error the same
import { coverIn, lifted, swing } from "../media/case.ts";

type Box = { left: number; top: number; width: number; height: number };
type Card = { id: string; box: Box; scroll: number; at: number };

/** Where `own` must start to lie exactly over `from`, with its corner as the origin. */
export const fromTo = (from: Box, own: Box) => ({ x: from.left - own.left, y: from.top - own.top, w: from.width / own.width, h: from.height / own.height });
/** The same shape within 4%, so growing one into the other stretches nothing. */
export const sameShape = (a: Box, b: Box) => Math.abs((a.width / a.height) / (b.width / b.height) - 1) < 0.04;

const FRAME = 1000 / 60;
/** A spring from `x` with speed `v` (a second) to `to`: where it is at each 60th of a second, until it stands. `z` under 1 goes a little past. */
export function spring({ k, z }: { k: number; z: number }, x = 0, v = 0, to = 1): number[] {
  const out = [x];
  while (out.length < 60 && (Math.abs(x - to) > 0.002 || Math.abs(v) > 0.05)) {
    for (let i = 0; i < 16; i++) { v += (k * (to - x) - 2 * z * Math.sqrt(k) * v) / 960; x += v / 960; }
    out.push(x);
  }
  out.push(to);
  return out;
}
const OPEN = { k: 330, z: 0.84 }, BACK = { k: 380, z: 0.9 }, LINE = { k: 340, z: 0.95 };

const between = (a: Box, b: Box, n: number): Box => ({ left: a.left + (b.left - a.left) * n, top: a.top + (b.top - a.top) * n, width: a.width + (b.width - a.width) * n, height: a.height + (b.height - a.height) * n });
/** The speed of something on its way from `a` to `b`, `v` ways a second, as ways a second from `at` to `to`. */
export function turned(a: Box, b: Box, v: number, at: Box, to: Box): number {
  const keys = ["left", "top", "width", "height"] as const, way = keys.map((k) => to[k] - at[k]), long = way.reduce((s, d) => s + d * d, 0);
  return long < 1 ? 0 : keys.reduce((s, k, i) => s + (b[k] - a[k]) * v * way[i], 0) / long;
}

const SLOW = 200; // ms to build the new page; past it the card would grow out of a frozen window
let hit: Card | undefined; // the card pressed last
let opened: Card[] = []; // the cards that opened a page, the latest last
let held: { copy: HTMLElement; real: HTMLElement } | undefined; // the picture that flies: a copy over the pages, and the one it stands for
let flight: { id: string; from: Box; to: Box; xs: number[]; move: Animation } | undefined; // its way

const root = () => document.documentElement;
const main = () => document.querySelector<HTMLElement>(".main")!;
const find = (id: string) => main().querySelector<HTMLElement>(`[data-grow="${CSS.escape(id)}"]`);
const isPicture = (el: HTMLElement) => !!coverIn(el) || el.matches(".sleeve") || !el.textContent?.trim();
const settle = () => { for (const a of main().getAnimations({ subtree: true })) if (/rise$/.test((a as CSSAnimation).animationName)) a.finish(); }; // no entrance of its own

/** The page's own space as one sheet: from under the bar to the bottom edge. */
function sheet(): Box {
  const p = main().querySelector<HTMLElement>(".page")!, r = boxOf(p), top = boxOf(main()).top + parseFloat(getComputedStyle(p).paddingTop) * (r.width / p.offsetWidth || 1) - 10;
  return { left: r.left + 12, top, width: r.width - 24, height: windowSize().h - top - 12 };
}

/** Call once from the layout: remembers the card under each press and click. */
export function watchGrow() {
  const note = (e: Event) => {
    const t = e.target as Element | null;
    const el = t?.closest?.<HTMLElement>(".main [data-grow]") ?? t?.closest?.(".main :is(a, button)")?.querySelector<HTMLElement>("[data-grow]");
    hit = el ? { id: el.dataset.grow!, box: boxOf(el), scroll: main().scrollTop, at: performance.now() } : undefined;
  };
  for (const e of ["pointerdown", "click"]) document.addEventListener(e, note, true);
}

export function clearGrow(): undefined {
  held?.copy.remove();
  if (held) held.real.style.visibility = "";
  held = flight = undefined;
  delete root().dataset.grow;
}

/** Nothing flies: the page came too late. The case goes on in the place where its cover stands now. */
function inPlace(el: HTMLElement | null, open: boolean): undefined {
  const was = coverIn(held?.copy), cover = coverIn(el);
  clearGrow();
  if (was && cover) swing(cover, open, { like: was });
}

const put = (n: HTMLElement, at: Box) => Object.assign(n.style, { left: `${at.left}px`, top: `${at.top}px`, width: `${at.width}px`, height: `${at.height}px` });
/** Lays a copy of a picture over the pages, at `at`, and hides the real one. A cover swings open as it leaves and shut on the way back, on from `was`. */
function lift(real: HTMLElement, at: Box, open: boolean, was = held?.copy): HTMLElement {
  const cover = coverIn(real), copy = cover ? lifted(cover, at) : (real.cloneNode(true) as HTMLElement);
  delete copy.dataset.grow;
  copy.inert = true;
  Object.assign(copy.style, { position: "absolute", zIndex: "9", /* over the wallpaper that lies on the page meanwhile (motion.ts) */ margin: "0", transformOrigin: "0 0", transition: "none", borderRadius: getComputedStyle(real).borderRadius }); // the box that gave it its corners stays behind
  for (const i of copy.querySelectorAll("img")) { i.loading = "eager"; i.decoding = "sync"; i.style.opacity = "1"; } // there in the first frame, with no fade of its own
  put(copy, at);
  document.querySelector(".room")!.append(copy);
  real.style.visibility = "hidden";
  if (cover) swing(coverIn(copy)!, open, { like: coverIn(was) ?? cover });
  held = { copy, real };
  return copy;
}

/** Starts the move of `el`, or of an empty card without one, from `start` to `to`. */
function play(kind: "open" | "fold", el: HTMLElement | null, start: Box, to: Box, id: string): Animation[] {
  const f = flight?.id === id ? flight : undefined, pic = el && isPicture(el) && sameShape(start, to);
  let v = 0;
  if (f && pic) { // he changed his mind while it flies: on from where it is, with the speed it has
    const at = Number(f.move.currentTime ?? 0) / FRAME, i = Math.min(f.xs.length - 2, Math.floor(at)), step = f.xs[i + 1] - f.xs[i];
    start = between(f.from, f.to, f.xs[i] + step * Math.min(1, at - i));
    v = turned(f.from, f.to, step * 60, start, to);
  }
  const was = held?.copy;
  clearGrow();
  root().dataset.grow = pic ? "picture" : kind;
  const { x, y, w, h } = fromTo(start, to);
  if (!pic) {
    const plate = document.querySelector<HTMLElement>(".growplate")!, duration = kind === "fold" ? 280 : 300;
    put(plate, to);
    const go = (frames: Keyframe[], easing: string) => plate.animate(frames, { duration, easing, fill: "both" });
    return [go([{ transform: `translate(${x}px, ${y}px) scale(${w}, ${h})` }, { transform: "none" }], "cubic-bezier(0.32, 0.72, 0, 1)"), go(kind === "open" ? [{ opacity: 1 }, { opacity: 1, offset: 0.4 }, { opacity: 0 }] : [{ opacity: 0 }, { opacity: 1, offset: 0.3 }, { opacity: 1, offset: 0.75 }, { opacity: 0 }], "linear")];
  }
  const copy = lift(el, to, kind === "open", was), xs = spring(kind === "fold" ? BACK : OPEN, 0, v);
  const move = copy.animate(xs.map((n) => ({ transform: `translate(${x * (1 - n)}px, ${y * (1 - n)}px) scale(${w + (1 - w) * n}, ${h + (1 - h) * n})` })), { duration: (xs.length - 1) * FRAME, fill: "both" });
  flight = { id, from: start, to, xs, move };
  return kind === "fold" ? [move] : [move, ...lines()];
}

/** The lines beside a big picture come in from the left, one after the other. */
const lines = () => [...main().querySelectorAll("[data-line] > *")].map((e, i) => {
  const xs = spring(LINE);
  return e.animate(xs.map((n) => ({ opacity: Math.min(1, n), transform: `translateX(${-18 * (1 - n)}px)` })), { duration: (xs.length - 1) * FRAME, delay: 70 + i * 28, fill: "backwards" });
});

/** At the start of a swap, while the old page stands. `fold`: this swap may go back into a card. `may`: a card could play.
    `opens`: one was pressed, so it does not go back into one.
    `land` runs once the new page stands and starts the moves; undefined means the swap plays its own move. */
export function growing(fold: boolean) {
  const last = opened.at(-1);
  const card = hit && performance.now() - hit.at < 600 && hit.id !== last?.id ? hit : undefined;
  hit = undefined;
  const now = last && find(last.id), was = now ? boxOf(now) : undefined, old = last && !card ? (was?.width ? was : sheet()) : undefined; // a big one with no room in this window has no size
  const id = card?.id ?? (fold ? last?.id : undefined), pic = id && flight?.id !== id ? find(id) : null;
  if (pic && isPicture(pic)) { const at = boxOf(pic); clearGrow(); lift(pic, at, !!card); } // it stands while its page fades
  else if (held && flight?.id === id) { const c = coverIn(held.copy); if (c) swing(c, !!card); }
  let t0 = 0;
  return {
    may: !!card || (fold && !!last),
    opens: !!card,
    start: () => { t0 = performance.now(); },
    land(): Animation[] | undefined {
      const slow = performance.now() - t0 > SLOW;
      if (card) {
        opened.push(card);
        const el = find(card.id);
        if (el && isPicture(el)) settle(); // the page's own entrance would move the picture under way
        const big = el ? boxOf(el) : undefined;
        if (slow) return inPlace(el, true);
        return big && isPicture(el!) && sameShape(card.box, big) ? play("open", el, card.box, big, card.id) : play("open", null, card.box, sheet(), card.id);
      }
      const i = opened.findLastIndex((o) => find(o.id));
      if (i < 0) return clearGrow();
      const o = opened[i], el = find(o.id)!;
      opened = opened.slice(0, i);
      if (!fold || slow || !old) return inPlace(el, false);
      main().scrollTop = o.scroll; // the card sits where it was pressed
      settle(); // it was open before
      let box = boxOf(el);
      if (box.top < 60 || box.bottom > windowSize().h) { el.scrollIntoView({ block: "center", behavior: "instant" }); box = boxOf(el); } // it moved, to Most used for one
      return play("fold", el, old, box, o.id);
    },
  };
}
