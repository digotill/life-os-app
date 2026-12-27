// The one fold of the app. What opens or closes in place moves as one piece: the lower edge of its card, what stands in it and all that
// stands below go up or down together, also when it lies in a card inside a card. The layout is the open one until the end:
// `translate`, `opacity` and `clip-path` move what stands in it, and an empty plate under a card is as high as the card looks. So no text is
// laid out anew. A press halfway turns it round with the speed it has. A page that gets shorter at its end lets go of the scroll with the same move.
// glides.ts calls it for each <details> and each button with `aria-expanded`, Unfold.svelte for a part that a page folds by itself.
import { rateOf } from "$lib/prefs-logic";
import { prefs } from "$lib/prefs.svelte";
import { pieces, veil } from "$lib/look/veil";
import { go, missing, stands, uncovered, type Go } from "./fold-logic";

type Item = { el: HTMLElement; d: number };
/** A card around it with a ground or a line of its own, and the plate that draws them meanwhile. */
type Box = Item & { plate: HTMLElement; was: { position: string; overflow: string } };
type Run = Go & {
  parts: HTMLElement[]; places: { top: number; height: number }[]; /** What is cut and fades: the parts, or the panes in them. */ views: { el: HTMLElement; top: number; height: number }[]; to: number; open: boolean; done: () => void;
  /** How much room it takes in all, how much of that is ever seen, and where its closed edge is from the top of the first part. */ size: number; seen: number; gap: number;
  under: Item[]; boxes: Box[]; page: number; pull: number; pulled: number; /** Its part left the page a frame ago: glides.ts brings it back when it has to fold. */ lost: boolean; scroller: HTMLElement | null;
};

const runs = new Map<HTMLElement, Run>(); // by the first part
const drawn = new Set<HTMLElement>(); // these hold a style of ours
const known = new WeakSet<Element>(); // moved by this file: glides.ts leaves them alone
const held: HTMLElement[] = []; // these scrollers do not follow what grows or shrinks: that is our work now
let frame = 0, last = 0, waiting: (() => void)[] = [];

export const folding = () => runs.size > 0;
export const foldOf = (e: Element) => runs.get(e as HTMLElement);
export const isFold = (e: Element) => known.has(e);
/** When no fold is on its way any more. */
export const stood = () => (runs.size ? new Promise<void>((r) => waiting.push(r)) : Promise.resolve());

const helper = (e: Element) => (e as HTMLElement).dataset?.edge !== undefined;
const flows = (e: Element) => !/fixed|sticky/.test(getComputedStyle(e).position);

/** Finds what moves, and how far: the page is looked at with the fold and without it, before anything is painted. */
function measure(r: Run) {
  const [first] = r.parts, main = (r.scroller = first.closest<HTMLElement>(".main")), at = main?.scrollTop ?? 0;
  const near: HTMLElement[] = [], around: HTMLElement[] = [];
  for (let n: HTMLElement = first; n.parentElement && !n.matches(".page, .main"); n = n.parentElement) {
    for (const s of n.parentElement.children) if (s !== n && s instanceof HTMLElement && !r.parts.includes(s) && !helper(s)) near.push(s);
    around.push(n.parentElement);
  }
  const top = (e: Element) => e.getBoundingClientRect().top + (main?.scrollTop ?? 0), high = (e: Element) => e.getBoundingClientRect().height;
  const look = () => [near.map(top), around.map(high)] as const;
  const boxes = r.parts.map((p) => p.getBoundingClientRect()), start = Math.min(...boxes.map((b) => b.top)), end = Math.max(...boxes.map((b) => b.bottom));
  const [tops, highs] = look(), old = r.parts.map((p) => p.style.cssText);
  // Out of the way, not hidden: what scrolls or plays in it stays as it is.
  r.parts.forEach((p, i) => { p.style.position = "absolute"; p.style.width = `${boxes[i].width}px`; });
  const [tops2, highs2] = look();
  r.parts.forEach((p, i) => { p.style.cssText = old[i]; });
  if (main && main.scrollTop !== at) main.scrollTop = at;
  const all = near.map((el, i) => ({ el, d: tops[i] - tops2[i], y: tops[i] - at })).filter((x) => x.d > 0.5), cards = around.map((el, i) => ({ el, d: highs[i] - highs2[i] })).filter((x) => x.d > 0.5);
  r.places = boxes.map((b) => ({ top: b.top - start, height: b.height }));
  r.views = r.parts.flatMap(pieces).map((el) => { const b = el.getBoundingClientRect(); return { el, top: b.top - start, height: b.height }; });
  r.size = Math.max(end - start, ...all.map((x) => x.d), ...cards.map((x) => x.d));
  r.gap = r.size - (end - start);
  const view = main?.getBoundingClientRect(), low = view?.bottom ?? innerHeight, sky = view?.top ?? 0;
  r.seen = start + r.size < sky ? 0 : Math.min(r.size, Math.max(0, low + 160 + r.pull - start));
  r.page = cards.at(-1)?.d ?? 0;
  r.under = all.filter((x) => x.y - x.d < low * 2 && x.y > sky - low && flows(x.el));
  const before = r.boxes;
  r.boxes = cards.filter(({ el }) => !el.matches(".page")).flatMap(({ el, d }) => {
    const kept = r.boxes.find((b) => b.el === el);
    if (kept) return [{ ...kept, d }];
    const b = plateOf(el);
    return b ? [{ ...b, el, d }] : [];
  });
  for (const b of before) if (!r.boxes.some((x) => x.el === b.el)) free(b);
}
/** Its ground, edge, shadow and blur on a plate of its own, as high as the card is seen. A cut through the card would end the blur of its
    glass (look.css), and draw its edge anew in every picture. */
function plateOf(el: HTMLElement): Pick<Box, "plate" | "was"> | undefined {
  const other = [...runs.values()].flatMap((r) => r.boxes).find((x) => x.el === el); // two folds in one card share it
  if (other) return other;
  const s = getComputedStyle(el), under = getComputedStyle(el, "::before"), clear = /^rgba\(.*, 0\)$|^transparent$/.test(s.backgroundColor) && s.backgroundImage === "none";
  if (clear && !parseFloat(s.borderBottomWidth) && s.boxShadow === "none") return;
  const blur = s.backdropFilter !== "none" ? s.backdropFilter : under.content !== "none" ? under.backdropFilter : "none", plate = document.createElement("i");
  plate.dataset.edge = plate.dataset.gone = "";
  plate.ariaHidden = "true";
  plate.style.cssText = `position:absolute;z-index:-1;pointer-events:none;box-sizing:border-box;margin:0;inset:-${s.borderTopWidth} -${s.borderRightWidth} auto -${s.borderLeftWidth}`;
  Object.assign(plate.style, { background: s.background, borderWidth: s.borderWidth, borderStyle: s.borderStyle, borderColor: s.borderColor, borderRadius: s.borderRadius, boxShadow: s.boxShadow, backdropFilter: blur });
  const { position, overflow } = el.style;
  if (/hidden|clip/.test(s.overflowY)) el.style.overflow = "visible"; // or its edge and shadow are cut off
  if (s.position === "static") el.style.position = "relative";
  el.append(plate);
  el.dataset.plate = "on";
  return { plate, was: { position, overflow } };
}
/** The card draws itself again. */
function free(b: Box) {
  if ([...runs.values()].some((r) => r.boxes.some((x) => x !== b && x.el === b.el))) return;
  b.plate.remove();
  Object.assign(b.el.style, b.was);
  b.el.dataset.plate = "off"; // its colours come back at once, not as a fade
  void getComputedStyle(b.el).backgroundColor;
  delete b.el.dataset.plate;
}

type Look = { translate?: string; clipPath?: string; opacity?: string };
/** Draws where all of them are now. */
function draw() {
  const moves = new Map<HTMLElement, number>(), cuts = new Map<Box["plate"], [Box, number]>(), now = new Map<HTMLElement, Look>();
  const set = (el: HTMLElement, look: Look) => now.set(el, { ...now.get(el), ...look });
  const px = (n: number) => Math.round(n * devicePixelRatio) / devicePixelRatio; // the scroll stops at whole points of the screen, so the moves do too
  let short = 0, scroller: HTMLElement | null = null;
  for (const r of runs.values()) {
    const outer = [...runs.values()].filter((o) => o !== r && o.parts.some((p) => p.contains(r.parts[0]))), inner = [...runs.values()].filter((i) => i !== r && r.parts.some((p) => p.contains(i.parts[0])));
    const far = (el: HTMLElement) => outer.some((o) => !o.parts.some((p) => p.contains(el))); // the outer fold moves that one
    const e = px(Math.min(r.e, r.size - Math.max(0, ...inner.map((i) => missing(i.size, i.seen, i.e))))), left = (d: number) => px(missing(d, r.seen, e));
    for (const { el, d } of r.under) if (!far(el)) moves.set(el, (moves.get(el) ?? 0) + left(d));
    for (const b of r.boxes) if (!far(b.el)) cuts.set(b.plate, [b, (cuts.get(b.plate)?.[1] ?? 0) + left(b.d)]);
    if (!outer.length && !r.open) { short += left(r.page); scroller = r.scroller; }
    const edge = e >= r.seen ? Infinity : e - r.gap;
    r.views.forEach(({ el: p, top, height }) => {
      const shows = uncovered(top, height, edge);
      set(p, { opacity: e < r.seen ? `${Math.min(1, (e / r.seen) * 1.7)}` : "" });
      if (shows < height) set(p, { clipPath: `inset(-20px -60px ${height - shows}px)` });
    });
  }
  for (const [el, y] of moves) if (y) set(el, { translate: `0 ${-y}px` });
  for (const [plate, [b, cut]] of cuts) plate.style.height = `${Math.max(0, b.el.offsetHeight - cut)}px`;
  for (const el of drawn) if (!now.has(el)) now.set(el, {});
  drawn.clear();
  for (const [el, { translate = "", clipPath = "", opacity = "" }] of now) {
    Object.assign(el.style, { translate, clipPath, opacity });
    if (translate || clipPath || opacity) drawn.add(el);
    veil(el, drawn.has(el));
  }
  if (scroller) {
    const end = Math.max(0, scroller.scrollHeight - scroller.clientHeight - short); // as far down as the page goes now
    if (scroller.scrollTop > end) scroller.scrollTop = end;
  }
}

const sizes = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver((all) => {
  // Rows that come while it moves: from here on it goes to the new end.
  const grown = new Set(all.map((x) => [...runs.values()].find((r) => r.parts.includes(x.target as HTMLElement))).filter((r) => !!r));
  for (const r of grown) if (r.parts[0].isConnected && r.parts.some((p, i) => Math.abs(p.getBoundingClientRect().height - r.places[i].height) > 0.5)) {
    const whole = r.e >= r.seen;
    measure(r);
    if (whole && !r.open) r.e = r.seen;
    if (r.open) r.to = r.seen;
    draw();
  }
});

function end(r: Run) {
  runs.delete(r.parts[0]);
  for (const p of r.parts) sizes?.unobserve(p);
  r.boxes.forEach(free);
  r.done();
}

function step(t: number) {
  frame = 0;
  const dt = Math.min(0.034, last ? (t - last) / 1000 : 0.016) * rateOf(prefs.speed); // a picture that came late makes it slower, never makes it jump
  last = t;
  for (const r of [...runs.values()]) {
    Object.assign(r, go(r, r.to, r.seen, Math.max(0, dt)));
    if (r.pull && r.scroller) { const by = r.pull * Math.min(1, r.e / r.seen) - r.pulled; r.pulled += by; r.scroller.scrollTop += by; }
    const lost = !r.parts[0].isConnected;
    if (stands(r, r.to) || (lost && r.lost)) { r.e = r.to; end(r); }
    r.lost = lost;
  }
  draw();
  if (runs.size) frame = requestAnimationFrame(step);
  else rest();
}
/** Nothing moves any more. */
function rest() {
  last = 0;
  for (const m of held.splice(0)) requestAnimationFrame(() => { if (!held.includes(m)) m.style.overflowAnchor = ""; });
  for (const w of waiting.splice(0)) w();
}

/** Opens or closes `parts`, which stand in the page one under the other, also while they close. `done` comes when nothing of it moves any
    more: then a part that closed leaves the page. `show`: a page that is scrolled goes along so that all of it is seen.
    `from`: goes on from that one, which it takes the place of. */
export function fold(parts: HTMLElement[], open: boolean, done: () => void = () => {}, { show = false, from }: { show?: boolean; from?: Go } = {}) {
  if (!parts.length) return done();
  let r = runs.get(parts[0]);
  const fresh = !r;
  r ??= { parts, places: [], views: [], e: 0, v: 0, to: 0, open, done, size: 0, seen: 0, gap: 0, under: [], boxes: [], page: 0, pull: 0, pulled: 0, lost: false, scroller: null };
  Object.assign(r, { open, done, pull: 0, lost: false });
  for (const p of parts) { known.add(p); p.inert = !open; }
  if (fresh) {
    measure(r);
    if (open && show && r.scroller) {
      const box = (parts[0].closest<HTMLElement>("[data-box]") ?? parts[0].parentElement!).getBoundingClientRect(), css = getComputedStyle(parts[0]), low = parts.at(-1)!.getBoundingClientRect().bottom + (parseFloat(css.scrollMarginBottom) || 0) - innerHeight, high = box.top - (parseFloat(css.scrollMarginTop) || 0);
      r.pull = Math.max(0, Math.min(low, high)); // never its own first line out of view
      r.seen = Math.min(r.size, r.seen + r.pull);
    }
    Object.assign(r, from ? { e: Math.min(from.e, r.seen), v: from.v } : { e: open ? 0 : r.seen });
    runs.set(parts[0], r);
  }
  r.to = open ? r.seen : 0;
  if (r.seen < 1 || document.hidden) { r.e = r.to; end(r); draw(); if (!runs.size) rest(); return; }
  if (r.scroller && !held.includes(r.scroller)) { held.push(r.scroller); r.scroller.style.overflowAnchor = "none"; }
  for (const p of parts) sizes?.observe(p);
  draw();
  frame ||= requestAnimationFrame(step);
}

/** Takes a fold off the page in the middle of its way, for the part that takes its place. */
export function takeOver(first: HTMLElement): Go | undefined {
  const r = runs.get(first);
  if (r) { end(r); return { e: r.e, v: r.v }; }
}
