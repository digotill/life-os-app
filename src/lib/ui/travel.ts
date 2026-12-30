// The page follows the hand first, and how fast it moves decides what is loaded. Every wall and long list uses this:
// `paceOf` says how fast a box scrolls, and `{@attach picture(url)}` gives an <img> its picture when its turn has come.
import { shared } from "$lib/shell/keep.svelte";
import { boxOf, windowSize } from "$lib/shell/half-place";
import { REST, Way, turns, type Pace, type Span } from "./travel-logic";

const ways = new WeakMap<Element, Way>();
const moving = new Map<Element, ReturnType<typeof setTimeout>>(); // the boxes that scroll now, most of the time one
const rests = new Set<() => void>();

shared(() => addEventListener("scroll", (e) => {
  const box = e.target instanceof Element ? e.target : document.documentElement;
  let w = ways.get(box);
  if (!w) ways.set(box, (w = new Way()));
  w.moved(box.scrollLeft, box.scrollTop, performance.now(), box.clientWidth, box.clientHeight);
  cover(box);
  clearTimeout(moving.get(box));
  moving.set(box, setTimeout(() => { moving.delete(box); if (!held) lift(); for (const f of [...rests]) f(); soon(); }, REST));
  soon();
}, { capture: true, passive: true }));

export const paceOf = (box: Element): Pace => (moving.has(box) ? ways.get(box)!.pace(performance.now()) : "still");
export const wayOf = (box: Element) => ways.get(box)?.way ?? 0;
/** Calls `f` each time something that scrolled stands again. Returns the end of it. */
export function onRest(f: () => void) { rests.add(f); return () => void rests.delete(f); }
/** Now, or once nothing on the page scrolls faster than slow. */
export const unhurried = () => new Promise<void>((go) => {
  const look = () => { if ([...moving.keys()].some((b) => /fast|middle/.test(paceOf(b)))) return; off(); go(); }, off = onRest(look);
  look();
});

/** The places in `els` in the order of their turn: `turns` with where they stand in the window and which way their page went. */
export function inTurn(els: Element[], at: Span[] = els.map(boxOf)) {
  const page = els[0]?.closest("main");
  return turns(at, 0, windowSize().h, page ? wayOf(page) : 0);
}

// ---- The cover ----
// Each thing that passes under a pointer that rests would play its hover: a third of the work of a wheel in Photos, and most of it in
// PC > Apps. So a clear cover lies over a page while it moves, below its bars. A press or a drag that comes meanwhile goes to what is under it.

let sheet: HTMLElement | undefined, held = false; // held: a button or a finger is down, and what it drags looks for what is under it
shared(() => {
  addEventListener("pointerdown", () => (held = true), { capture: true, passive: true });
  for (const e of ["pointerup", "pointercancel"]) addEventListener(e, () => { held = false; setTimeout(lift); }, { capture: true, passive: true }); // after its click
});
const lift = () => sheet?.remove();
function cover(box: Element) {
  if (held || !box.matches("main.main") || !matchMedia("(hover: hover)").matches) return;
  if (!sheet) {
    sheet = Object.assign(document.createElement("div"), { onclick: through, onpointerdown: pressed });
    sheet.style.cssText = "position: absolute; top: 0; left: 0; right: 0; z-index: 3";
  }
  sheet.style.height = `${box.scrollHeight - 2}px`; // scrollHeight is rounded up: a cover as high makes the page longer, it scrolls at its end, and is covered for ever
  if (sheet.parentElement !== box) box.append(sheet);
}
/** What a hand drags begins with the press, and looks for what is under it once it moves. */
function pressed(e: PointerEvent) {
  const at = document.elementsFromPoint(e.clientX, e.clientY).find((x) => x !== sheet), over = new AbortController(), how = { capture: true, signal: over.signal };
  e.stopPropagation(); // what is under it hears the press once
  addEventListener("pointermove", (m) => { if (Math.hypot(m.clientX - e.clientX, m.clientY - e.clientY) > 3) { lift(); over.abort(); } }, how);
  for (const up of ["pointerup", "pointercancel"]) addEventListener(up, () => over.abort(), how);
  at?.dispatchEvent(new PointerEvent("pointerdown", e));
}
function through(e: MouseEvent) {
  lift();
  const at = document.elementFromPoint(e.clientX, e.clientY);
  at?.closest<HTMLElement>("a, button, input, textarea, select, [tabindex], [contenteditable]")?.focus({ preventScroll: true });
  at?.dispatchEvent(new MouseEvent("click", e));
}

// ---- Pictures ----

// So many begin in one frame, and so many are on their way at once. While nothing moves no frame can be lost, so more come together: a page
// that waits for its pictures before it moves (motion.ts) starts sooner by that.
const FEW = 4, MOST = 12, STILL = { few: 16, most: 32 };
const stands = () => !moving.size && (document.documentElement.dataset.vt === undefined || document.documentElement.dataset.stands === undefined);
const AHEAD = 300; // px beyond the screen
type Wish = { src: string; /** undefined: nobody looked yet */ near?: boolean; busy: boolean };
const line = new Map<HTMLImageElement, Wish>();
let flying = 0, frame = 0;
let eye: IntersectionObserver | undefined;
const seen: IntersectionObserverCallback = (all) => {
  for (const e of all) {
    const img = e.target as HTMLImageElement, w = line.get(img);
    if (!w) continue;
    w.near = e.isIntersecting;
    if (!w.near) back(img, w);
  }
  soon();
};
/** Asked for, and nobody sees it any more: the browser stops reading it. */
function back(img: HTMLImageElement, w: Wish) {
  if (!w.busy) return;
  w.busy = false;
  flying--;
  img.removeAttribute("src");
}
// After the frame is drawn: where things stand is known then, and asking for it lays nothing out.
const soon = () => { if (line.size) frame ||= requestAnimationFrame(() => setTimeout(() => { frame = 0; give(); })); };

function give() {
  const boxes = [...moving.keys()], over = new Map(boxes.map((b) => [b, paceOf(b)]));
  const mine = (img: Element) => boxes.find((b) => b.contains(img));
  const waits = [...line].filter(([img, w]) => { if (w.near === false || w.busy) return false; const b = mine(img); return !b || over.get(b) === "slow" || over.get(b) === "still"; });
  const { few, most } = stands() ? STILL : { few: FEW, most: MOST };
  if (!waits.length || flying >= most) return;
  const high = windowSize().h, at = waits.map(([img, w]) => { const b = boxOf(img); w.near ??= b.width > 0 && b.bottom > -AHEAD && b.top < high + AHEAD; return b; });
  const next = inTurn(waits.map(([img]) => img), at).filter((i) => waits[i][1].near).slice(0, Math.min(few, most - flying));
  for (const i of next) begin(...waits[i]);
  if (next.length && next.length < waits.length) soon();
}
function begin(img: HTMLImageElement, w: Wish) {
  w.busy = true;
  flying++;
  img.src = w.src;
  // Read and decoded, or not to be read: its own onload and onerror say which.
  const end = () => { if (!w.busy) return; w.busy = false; flying--; if (line.get(img) === w) { line.delete(img); eye!.unobserve(img); } soon(); };
  img.decode().then(end, () => { if (w.busy && img.complete) end(); else if (w.busy) { img.addEventListener("load", end, { once: true }); img.addEventListener("error", end, { once: true }); } });
}

/** The picture of an <img>, in place of its `src`. One the browser still has is there at once. Any other waits until it is near the screen
    and the page is slow or stands, and is given back when it leaves the screen before it came. */
export const picture = (src: string) => (img: HTMLImageElement) => {
  if (!src) return;
  const had = img.naturalWidth; // a sharper one takes the place of the one that shows, and is read already (Thumb)
  img.src = src; // nothing is asked for in this turn: a picture that is here is complete at once
  if (had || (img.complete && img.naturalWidth)) return;
  img.removeAttribute("src");
  const w: Wish = { src, busy: false };
  line.set(img, w);
  (eye ??= new IntersectionObserver(seen, { scrollMargin: `${AHEAD}px`, rootMargin: `${AHEAD}px` })).observe(img);
  soon();
  return () => { back(img, w); if (line.get(img) === w) line.delete(img); eye!.unobserve(img); };
};
