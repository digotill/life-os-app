// Two pages side by side: where things are in a half. A half shows its page smaller (split-logic.ts), so a point of the window is not the
// same point in the page. For the code of a page its half is the window: getBoundingClientRect, the place of the mouse, innerWidth and
// elementFromPoint say it in the page's own pixels, from the corner of the half. So no page and no menu has to know that it stands in one,
// and what one of them measures it can write back as `left` or `top`.
// What belongs to the frame of the app and draws over the pages (the bubble of a name, the picker of a day, a ring round a tick) asks
// `boxOf` and `spotOf` here: they answer for the window. With one page nothing is changed and both ways say the same.
import type { Kept } from "./keep.svelte";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { asked } from "./here.ts";

/** `x` and `y`: its corner in the window. `z`: its scale. `w` and `h`: how large it is to its page. */
export type Half = { x: number; y: number; z: number; w: number; h: number };
/** What takes the whole window, over both halves. The same list stands in split.css. */
const WHOLE = ".view, .reader, .pf, .film, .clipedit, .hands";

/** Something covers the whole window: no key may change the pages below it. */
export const covered = () => !!document.querySelector(`.layers > :is(${WHOLE})`);

const halves = new Map<Element, Half>();
let held: Half | null | undefined; // the one a button of the mouse went down in, null for the frame: a drag that leaves it still speaks to it
let undo: (() => void)[] = [];

/** The half this part stands in. Undefined with one page, for a part of the frame, and for what takes the whole window. */
export function halfOf(of: unknown): Half | undefined {
  if (!halves.size) return;
  const el = of instanceof Element ? of : of instanceof Node ? of.parentElement : undefined, box = el?.closest(".duo"), half = box && halves.get(box);
  if (!half) return;
  return el!.closest(".layers")?.querySelector(`:scope > :is(${WHOLE})`) ? undefined : half;
}
const ofPage = (p: Kept) => { const box = p.into?.parentElement, l = box?.querySelector(":scope > .layers"); return box && !l?.querySelector(`:scope > :is(${WHOLE})`) ? halves.get(box) : undefined; };
const ofEvent = (e: Event | undefined) => (e ? (held !== undefined && !(/move$/.test(e.type) && !(e as MouseEvent).buttons) && /^(pointer|mouse)/.test(e.type) ? (held ?? undefined) : halfOf(e.target)) : undefined);
/** The half whose code runs now. In a drag that goes on by itself, such as a page that scrolls under the hand: the one it began in. */
const ofNow = () => { const p = asked(); return p === null ? (window.event ? ofEvent(window.event) : (held ?? undefined)) : p && ofPage(p); };
/** The same for a size alone: what comes later, such as after an answer from Rust, is about the active half. */
const sizeNow = () => ofNow() ?? (asked() === null && !window.event ? [...halves].find(([b]) => b.classList.contains("stage") && !b.querySelector(`:scope > .layers > :is(${WHOLE})`))?.[1] : undefined);

/** Seen from the half. A part that is not drawn has no place, there as here. */
const rectIn = (r: DOMRect, h: Half) => (!r.width && !r.height && !r.x && !r.y ? r : new DOMRect((r.x - h.x) / h.z, (r.y - h.y) / h.z, r.width / h.z, r.height / h.z));
const real: { box?: () => DOMRect; under?: Document["elementFromPoint"]; x?: () => number; y?: () => number } = {};

/** Where it stands in the window, for what the frame draws over a page. */
export const boxOf = (e: Element): DOMRect => (real.box ? real.box.call(e) : e.getBoundingClientRect());
/** Where the mouse is in the window. */
export const spotOf = (e: MouseEvent): { x: number; y: number } => (real.x ? { x: real.x.call(e), y: real.y!.call(e) } : { x: e.clientX, y: e.clientY });
export const elementAt = (x: number, y: number) => (real.under ? real.under.call(document, x, y) : document.elementFromPoint(x, y));
/** The size of the window, for what the frame draws over the pages. */
export const windowSize = () => ({ w: document.documentElement.clientWidth, h: document.documentElement.clientHeight });
/** The size of what a part stands in: its half, or the window. For the frame, when it works on a page. */
export const roomOf = (of: unknown): { w: number; h: number } => halfOf(of) ?? windowSize();
/** From where to where a part has room, in the window: its half, or all of it. For what the frame draws at a field of a page. */
export const sidesOf = (of: unknown): { left: number; right: number } => { const h = halfOf(of); return h ? { left: h.x, right: h.x + h.w * h.z } : { left: 0, right: windowSize().w }; };
/** How near the top a list may come. Over a half lies the strip with the window's own buttons and the tabs: there a press moves the window. */
export const lidOf = (of: Element): number => (halfOf(of) ? parseFloat(of.closest<HTMLElement>(".duo")!.style.getPropertyValue("--top")) - 6 : 8);
/** Where a page puts what flies over it: a node with `position: fixed` lies there in the page's own px. */
export const overPage = (): Element => document.querySelector(".duo.stage") ?? document.body;

function change<T extends object, K extends keyof T & string>(at: T, key: K, make: (was: PropertyDescriptor) => PropertyDescriptor) {
  const was = Object.getOwnPropertyDescriptor(at, key);
  if (!was?.configurable) return;
  Object.defineProperty(at, key, make(was));
  undo.push(() => Object.defineProperty(at, key, was));
}
function start() {
  const down = (e: PointerEvent) => { held = halfOf(e.target) ?? null; }, up = () => { setTimeout(() => (held = undefined)); }; // after all who hear of it
  for (const [n, f] of [["pointerdown", down], ["pointerup", up], ["pointercancel", up]] as const) { addEventListener(n, f as EventListener, true); undo.push(() => removeEventListener(n, f as EventListener, true)); }
  for (const kind of [Element.prototype, Range.prototype]) {
    const of = (me: unknown) => halfOf(me instanceof Range ? me.commonAncestorContainer : me);
    // `window`: the browser's own one, for a check from outside (scripts/e2e/cdp.mjs).
    change(kind, "getBoundingClientRect", (was) => ({ ...was, value: Object.assign(function (this: Element) { const r = was.value.call(this) as DOMRect, h = of(this); return h ? rectIn(r, h) : r; }, { window: was.value }) }));
    change(kind, "getClientRects", (was) => ({ ...was, value(this: Element) { const all = was.value.call(this) as DOMRectList, h = of(this); return h ? Object.assign([...all].map((r) => rectIn(r, h)), { item: (i: number) => (all[i] ? rectIn(all[i], h) : null) }) : all; } }));
  }
  const spot = (proto: object, half: (e: never) => Half | undefined) => {
    for (const [k, way] of [["clientX", "x"], ["clientY", "y"], ["x", "x"], ["y", "y"], ["pageX", "x"], ["pageY", "y"]] as const)
      change(proto as Record<string, unknown>, k, (was) => ({ ...was, get(this: never) { const n = was.get!.call(this) as number, h = half(this); return h ? (n - h[way]) / h.z : n; } }));
  };
  spot(MouseEvent.prototype, ofEvent);
  if (typeof Touch !== "undefined") spot(Touch.prototype, (t: Touch) => halfOf(t.target));
  for (const k of ["elementFromPoint", "elementsFromPoint", "caretPositionFromPoint", "caretRangeFromPoint"] as const)
    change(Document.prototype as unknown as Record<string, unknown>, k, (was) => ({ ...was, value(this: Document, x: number, y: number, ...o: unknown[]) { const h = ofNow(); return h ? was.value.call(this, x * h.z + h.x, y * h.z + h.y, ...o) : was.value.call(this, x, y, ...o); } }));
  for (const [k, way] of [["innerWidth", "w"], ["innerHeight", "h"]] as const) change(window as unknown as Record<string, unknown>, k, (was) => ({ ...was, get: () => sizeNow()?.[way] ?? was.get!.call(window) }));
}

/** Says where a half stands now. */
export function placeHalf(box: Element, half: Half) {
  if (!halves.size) {
    // Asked before they change.
    real.box = Element.prototype.getBoundingClientRect; real.under = Document.prototype.elementFromPoint;
    real.x = Object.getOwnPropertyDescriptor(MouseEvent.prototype, "clientX")?.get; real.y = Object.getOwnPropertyDescriptor(MouseEvent.prototype, "clientY")?.get;
    start();
  }
  halves.set(box, half);
}
/** One page again: everything is as the browser made it. */
export function noHalves() {
  halves.clear();
  for (const f of undo.splice(0)) f();
  held = undefined;
  real.box = real.under = real.x = real.y = undefined;
}
