// The cover of a film, a series, a comic or a game is a case. Pressed, its front swings open round a spine, and what it opens comes out of
// it. On the way back it swings shut. One number moves it, 0 is shut and 1 is open, so another press halfway turns it round from there.
//   swing(cover, open)          one cover, in its place
//   use:comesOut={part}         a window over everything, such as a film: `part` of it comes out of the cover that was pressed
//   goesIn(node)                before that window closes: it goes back into its cover
//   data-opens                  on a button that opens the cover beside it, in the banner or on the page of a series
//   caseOf()                    for a press that opens no window, such as the start of a game
// A cover flies into the page of its series in shell/grow.ts, which swings it on the way. The spine and the inside are there only while the
// case is not shut, so a wall of covers costs nothing.

// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { now, part, run, spring, type Way } from "./unfold.ts";
// @ts-expect-error the same
import { boxOf, halfOf } from "../shell/half-place.ts";

const SPINE = 14, OPEN = 35, FADE = 150; // px, degrees and ms
export const PACE = 0.0262; // it takes about 320 ms
/** A small cover in a line has a small spine. */
export const spineOf = (w: number) => Math.min(SPINE, w / 10);
/** The front of a case `w` px wide: its left edge is the hinge, and the spine comes out beside it. */
export const front = (w: number, x: number) => `perspective(${Math.round(w * 7)}px) translateX(${(spineOf(w) * x).toFixed(2)}px) rotateY(${(-OPEN * x).toFixed(2)}deg)`;

type Case = { back: HTMLElement; /** 0 or 1 when it stands */ x: number; way?: Way };
const cases = new WeakMap<HTMLElement, Case>();
/** How far it is open, and how fast it moves. */
const at = (cover: HTMLElement) => { const c = cases.get(cover); return !c ? { x: 0, v: 0 } : c.way ? now(c.way) : { x: c.x, v: 0 }; };
/** The one inside this box, or the box itself. */
export const coverIn = (box: Element | null | undefined) => (box?.matches(".cover") ? (box as HTMLElement) : box?.querySelector<HTMLElement>(":scope > .cover")) ?? undefined;

/** The back of the case with its spine, right behind the cover. A copy of an open one brings its own along. */
function backOf(cover: HTMLElement): HTMLElement {
  const had = cover.previousElementSibling as HTMLElement | null;
  if (had?.matches(".case")) return had;
  const back = document.createElement("span"), box = cover.parentElement!;
  back.className = "case";
  back.ariaHidden = "true";
  back.dataset.of = cover.dataset.shape;
  back.innerHTML = "<i></i><b></b>";
  const alone = box === cover.offsetParent && box.offsetWidth === cover.offsetWidth; // then it follows the size of the cover
  Object.assign(back.style, alone ? { inset: "0" } : { left: `${cover.offsetLeft}px`, top: `${cover.offsetTop}px`, width: `${cover.offsetWidth}px`, height: `${cover.offsetHeight}px` });
  back.style.setProperty("--spine", `${spineOf(cover.offsetWidth)}px`);
  back.style.setProperty("--case", getComputedStyle(cover).getPropertyValue("--accent")); // also while it flies out of a page with colours of its own
  cover.before(back);
  return back;
}

/** Swings the front open or shut, on from where it is, or from where `like` is: the same cover in another place. `still`: it stands there at once. */
export function swing(cover: HTMLElement, open: boolean, { like = cover, still = false } = {}) {
  const w = cover.offsetWidth, to = open ? 1 : 0, from = at(like), had = cases.get(cover);
  if (!w || (!had && !open && !from.x)) return;
  if (had?.way && had.way.spring.to === to && !still) return; // on its way there
  const back = had?.back ?? backOf(cover), inside = back.firstElementChild as HTMLElement, slide = (x: number) => ({ transform: `translateX(${(spineOf(w) * x).toFixed(2)}px)` });
  const stand = () => {
    if (open) { cover.style.transform = front(w, 1); inside.style.transform = slide(1).transform; cases.set(cover, { back, x: 1 }); }
    else { back.remove(); cover.style.transform = cover.style.transformOrigin = cover.style.transition = ""; cases.delete(cover); }
  };
  cover.style.transformOrigin = "0 50%";
  cover.style.transition = "none"; // the one for the mouse over it would play the way a second time
  const old = had?.way?.runs;
  if (still || (from.x === to && !from.v)) stand();
  else {
    const s = spring(from.x, from.v, to, PACE), runs = run([[cover, (x) => ({ transform: front(w, x) })], [inside, slide]], s);
    cases.set(cover, { back, x: to, way: { spring: s, runs } });
    runs[0].onfinish = () => { stand(); for (const a of runs) a.cancel(); };
  }
  for (const a of old ?? []) { a.onfinish = null; a.cancel(); }
}
const open = new WeakSet<HTMLElement>(); // those that stand open by themselves
/** The cover on the page of its series stands open, from the first frame. Not measured before: the page is still being built. */
export const stoodOpen = (box: HTMLElement) => { const c = coverIn(box); if (c) { open.add(c); requestAnimationFrame(() => c.isConnected && !cases.has(c) && swing(c, true, { still: true })); } };

// ---- What was pressed ----
let hit: { cover: HTMLElement; /** in the window */ box: DOMRect; /** in its page, which a half shows smaller */ own: DOMRect; at: number } | undefined;
if (typeof document !== "undefined") document.addEventListener("click", (e) => {
  const b = (e.target as Element | null)?.closest?.("button, a, [data-opens]"), of = b?.matches("[data-opens]") ? b.closest(".banner, .hero") : b;
  const cover = b?.matches(".cover") ? (b as HTMLElement) : of?.querySelector<HTMLElement>(".cover");
  hit = cover ? { cover, box: boxOf(cover), own: cover.getBoundingClientRect(), at: performance.now() } : undefined;
}, true);
/** The cover that was pressed just now. */
export const pressed = () => (hit && performance.now() - hit.at < 600 && hit.cover.isConnected && hit.box.width ? hit : undefined);

/** Opens the cover that was pressed just now. The answer puts it back as it was. */
export function caseOf(): () => void {
  const p = pressed();
  if (!p) return () => {};
  const { cover } = p;
  swing(cover, true);
  return () => { if (cover.isConnected) swing(cover, open.has(cover)); };
}

/** The same cover once more, at `box`, for what lies over the page. */
export function lifted(cover: HTMLElement, box: { left: number; top: number; width: number; height: number }): HTMLElement {
  const copy = document.createElement("span"), back = cover.previousElementSibling;
  if (back?.matches(".case") && !cases.get(cover)?.way) copy.append(back.cloneNode(true));
  copy.append(cover.cloneNode(true));
  copy.inert = true;
  Object.assign(copy.style, { position: "absolute", left: `${box.left}px`, top: `${box.top}px`, width: `${box.width}px`, height: `${box.height}px`, pointerEvents: "none" });
  for (const i of copy.querySelectorAll("img")) { i.loading = "eager"; i.decoding = "sync"; i.style.opacity = "1"; }
  const c = copy.lastElementChild as HTMLElement;
  delete c.dataset.grow;
  Object.assign(c.style, { position: "absolute", inset: "0", width: "100%", margin: "0", transition: "none" });
  return copy;
}

type Out = { el: HTMLElement; cover?: HTMLElement; copy?: HTMLElement; z: number; dx: number; dy: number; way?: Way; end: () => void; shut: () => void };
const outs = new WeakMap<HTMLElement, Out>();
let going: (() => void) | undefined; // ends what still goes back into its case

/** How the part and the copy of the cover look on the way: 0 is in the case, 1 is out of it. */
const looks = (o: Pick<Out, "z" | "dx" | "dy">) => [
  (x: number) => ({ transform: `translate(${(o.dx * (1 - x)).toFixed(1)}px, ${(o.dy * (1 - x)).toFixed(1)}px) scale(${(o.z + (1 - o.z) * x).toFixed(4)})`, opacity: part(x, 0.1, 0.6) }),
  (x: number) => ({ opacity: 1 - part(x, 0.6, 1) }),
] as const;
const way = (box: DOMRect, own: DOMRect) => ({ z: box.width / own.width, dx: box.left + box.width / 2 - own.left - own.width / 2, dy: box.top + box.height / 2 - own.top - own.height / 2 });

/** For a window over the page. Its ground is there from the first moment. On it the pressed cover opens and goes, and `what` comes out of it.
    Opened by a button with no cover beside it, the window fades in. `goesIn` before it closes sends it back. */
export function comesOut(node: HTMLElement, what: string) {
  const p = pressed(), el = what ? node.querySelector<HTMLElement>(what) : undefined;
  if (!el) return;
  going?.();
  const o: Out = { el, z: 1, dx: 0, dy: 0, end: () => {}, shut: () => {} };
  outs.set(node, o);
  if (!p) { if (node.matches(".film, .reader")) node.animate([{ opacity: 0 }, { opacity: 1 }], FADE); return; }
  const { cover } = p, box = halfOf(node) ? p.own : p.box, copy = lifted(cover, box), back = caseOf(), own = el.getBoundingClientRect();
  node.append(copy);
  swing(coverIn(copy)!, true, { like: cover });
  Object.assign(o, { cover, copy, ...way(box, own), shut: () => { o.shut = () => {}; back(); } });
  const [mine, its] = looks(o), s = spring(0, 0, 1, PACE), runs = run([[el, mine], [copy, its]], s);
  o.way = { spring: s, runs };
  o.end = () => { o.way = undefined; for (const a of runs) a.cancel(); copy.remove(); };
  runs[0].onfinish = o.end;
  return { destroy() { o.end(); o.shut(); } };
}

/** The window closes: call it before the window goes. What is left of it goes the same way back into its case, over the page that is there
    already. A film stops in this moment. With its cover out of sight it fades. */
export function goesIn(node: HTMLElement | undefined) {
  const o = node && outs.get(node);
  if (!node || !o) return;
  outs.delete(node);
  const { el, cover } = o, half = halfOf(node), { x, v } = o.way ? now(o.way) : { x: 1, v: 0 };
  o.end();
  const back = cover?.previousElementSibling; // it stands still behind the open front, so its box is the place
  const box = cover?.isConnected && !half && !el.style.transform ? boxOf(back?.matches(".case") ? back : cover) : undefined; // one that a finger pulled down fades
  const seen = !!box?.width && box.left < innerWidth && box.right > 0 && box.top < innerHeight && box.bottom > 0, own = el.getBoundingClientRect();
  for (const f of node.querySelectorAll("video")) f.pause();
  for (const f of node.querySelectorAll("iframe")) f.remove();

  const root = node.cloneNode(false) as HTMLElement, look = getComputedStyle(node), ground = document.createElement("div");
  for (const n of ["id", "role", "aria-modal", "aria-label", "tabindex"]) root.removeAttribute(n);
  root.inert = true;
  root.dataset.gone = "";
  Object.assign(ground.style, { position: "absolute", inset: "0", zIndex: "-1", background: look.background, boxShadow: look.boxShadow });
  Object.assign(root.style, { background: "none", boxShadow: "none", pointerEvents: "none", animation: "none", transition: "none" });
  (half ? node.parentElement! : document.body).append(root);
  for (const c of [...node.childNodes]) if ("moveBefore" in root && c.isConnected) (root as unknown as { moveBefore(e: Node, at: null): void }).moveBefore(c, null); else root.append(c);
  let runs: Animation[];
  if (seen) {
    const at = { ...o, ...way(box!, own) }, s = spring(x, v, 0, PACE), [mine, its] = looks(at), copy = lifted(cover!, box!);
    const beside = ([...root.children] as HTMLElement[]).filter((c) => c !== el).map((c): [HTMLElement, number] => [c, +getComputedStyle(c).opacity]);
    root.prepend(ground);
    root.append(copy);
    swing(coverIn(copy)!, false, { like: cover });
    runs = run([[el, mine], [copy, its], [ground, (x) => ({ opacity: part(x, 0, 0.7) })], ...beside.map(([c, most]): [HTMLElement, (x: number) => Keyframe] => [c, (x) => ({ opacity: most * part(x, 0.4, 1) })])], s);
  } else {
    root.prepend(ground);
    runs = [root.animate([{ opacity: node.style.opacity || 1 }, { opacity: 0 }], { duration: FADE, fill: "both" })];
  }
  o.shut();
  const over = (going = () => { if (going === over) going = undefined; runs[0].onfinish = null; root.remove(); });
  runs[0].onfinish = over;
}
