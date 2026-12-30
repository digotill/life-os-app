// Each name of the menu comes back as it was left. The last few pages stay alive behind the one that shows: their state, their fields
// and what is open in them. Three things make that cheap and quiet:
//   - Svelte lets them rest. A page that waits is in a way out that never ends (Kept.svelte), so none of its effects run.
//   - Their nodes are taken out of the document: no layout, no style, no picture, and nothing that looks for a part of a page finds them.
//     A video that leaves the document stops by itself.
//   - They hear nothing. What a page listens for on the window, and its timers, reach it only while it shows. What it missed, such as
//     "look at your files again", it hears once when it is back.
// A page behind the PIN is never kept (`shut` in nav.ts, `never` below).
import { dropTip } from "$lib/viz/tip";
import { untrack } from "svelte";
import { afterSwap, moving, whenStill } from "$lib/motion";
import { here } from "./here";
import { isOf } from "./keep-logic";
import type { Own } from "./routes";
import type { Address } from "./split.svelte";

export { here };
/** Belongs to a moment under the hand: a page that did not show then has no use for it later. */
const NOW = /^(key|pointer|mouse|wheel|touch|click|dblclick|auxclick|contextmenu|input|before|paste|copy|cut|drag|drop|message|scroll|select|focusin|focusout)/;
/** Goes to one page only, when two show. */
const KEYS = /^(key|paste|copy|cut)/;
/** A press on a name or a tab that leads away from this page. It is no press beside what is open here: a menu, a date picker or a half
    written event would close, and be gone on the way back. */
const leads = (page: Kept, e: Event) => {
  const a = e.type === "pointerdown" && (e.target as Element).closest?.<HTMLAnchorElement>("a[data-area], a[data-sub]");
  return !!a && !isOf(page.id, a.pathname);
};
type Ear = { page: Kept; type: string; call: (e?: Event) => unknown; missed?: Event | true };

export class Kept {
  id: string;
  seen = 0;
  /** It is the page that shows. An `$effect` that reads it runs again when the page is back. */
  on = $state(true);
  /** Behind the PIN, such as Photos with its private part open: it goes as soon as it is left. */
  never = false;
  /** It was dropped. */
  gone = false;
  el: HTMLElement | undefined;
  /** Its own copy of the page, so it does not need the router (routes.ts). */
  own?: Own;
  // Two pages side by side (split.svelte.ts):
  /** Its address while it stands beside the router's page. */
  at = $state.raw<Address>();
  /** It stands in a half, and is laid out so wide there (likeOf in split-logic.ts). 0: it has the whole room. */
  half = $state(0);
  /** The other page has the keys. */
  quiet = false;
  /** The box that scrolls it, when that is not the only one. */
  into: HTMLElement | undefined;
  /** Counts the times it came to stand in another box that scrolls. What holds on to that box reads it, or asks `inBox`. */
  moved = $state(0);
  #box: Element | null | undefined; // the one it stood in when it was left
  #layers: HTMLElement | undefined;
  #inner = new Map<Element, [number, number]>(); // the boxes in it that were scrolled
  #ways = new Set<() => void | (() => void)>();
  #back: (() => void)[] = [];
  ears = new Set<Ear>();

  constructor(id: string, never: boolean) { this.id = id; this.never = never; }

  /** What lies over the page, such as a window with a form: it goes and comes back with the page. */
  get layers() {
    this.#layers ??= Object.assign(document.createElement("div"), { className: "layers" });
    if (this.on && !this.#layers.isConnected) (this.into?.parentElement ?? document.querySelector(".stage"))?.append(this.#layers);
    return this.#layers;
  }
  /** Runs when the page is left. What it gives runs when the page is back. */
  leaves(run: () => void | (() => void)) { this.#ways.add(run); return () => void this.#ways.delete(run); }
  scrolled(e: Element) { if (this.el?.contains(e) || this.#layers?.contains(e)) this.#inner.set(e, [e.scrollLeft, e.scrollTop]); }
  holds(find: (root: Element) => boolean) { return [this.el, this.#layers].some((e) => e && find(e)); }

  hide() {
    if (!this.on) return;
    this.on = false;
    dropTip();
    this.#back = [...this.#ways].map((f) => f()).filter((f) => !!f);
    this.#box = this.el?.parentElement;
    this.el?.remove();
    this.#layers?.remove();
  }
  #scroll() { for (const [e, [x, y]] of this.#inner) if (e.isConnected) e.scrollTo({ left: x, top: y, behavior: "instant" }); else this.#inner.delete(e); }
  /** It goes on in another box while it shows, as it is: a film plays on. */
  moveTo(main: HTMLElement) {
    const was = this.el?.parentElement;
    this.into = main;
    const put = (box: Element | null, e?: HTMLElement) => { if (e?.isConnected && box) if ("moveBefore" in box) (box as unknown as { moveBefore(e: Node, at: null): void }).moveBefore(e, null); else (box as Element).append(e); };
    put(main, this.el);
    put(main.parentElement, this.#layers);
    this.#scroll();
    if (was && was !== main) this.moved++;
  }
  /** Its files may have changed: it reads them again, as when the window gets the focus. */
  looks() { for (const ear of [...this.ears]) if (this.on && ear.type === "focus") ear.call(new Event("focus")); }
  show(main: HTMLElement) {
    if (this.on) return;
    this.on = true;
    if (this.el) main.append(this.el);
    if (this.#layers) this.layers;
    this.#scroll();
    if (this.#box && this.#box !== main) this.moved++;
    for (const f of this.#back.splice(0)) f();
    // Its files may have changed meanwhile. It asks after the change of the page: nothing is read or drawn while that moves.
    afterSwap().then(() => {
      for (const ear of [...this.ears]) {
        if (!this.on) return;
        const e = ear.missed ?? (ear.type === "focus" ? new Event("focus") : undefined);
        ear.missed = undefined;
        if (e) ear.call(e === true ? undefined : e);
      }
    });
  }
}

/** A part of a page that rests by itself (Behind.svelte). Where it stands and who has the keys is asked of the page around it. */
export function partOf(page: Kept | undefined): Kept {
  const part = new Kept(page?.id ?? "", false);
  if (page) for (const k of ["at", "half", "quiet", "into", "gone", "layers"] as const) Object.defineProperty(part, k, { get: () => page[k], set() {} });
  return part;
}

/** The pages that are alive: the one that shows, and those behind it. The layout keeps the list. */
export const living = { pages: [] as Kept[] };
/** It shows, or it belongs to the frame. */
export const shows = (page: Kept | undefined) => page?.on ?? true;
/** In a component: `run` when its page is left, and what it gives when the page is back. */
export const leaves = (run: () => void | (() => void)) => { const page = here(); $effect(() => page?.leaves(run)); };

/** In a component: `run` gives what ends it. It is ended when the page is left, and runs again when the page is back. */
export function whileShown(run: () => (() => void) | void) {
  const page = here();
  $effect(() => {
    let end = run();
    const off = untrack(() => page?.leaves(() => { end?.(); return () => { end = run(); }; }));
    return () => { off?.(); if (shows(page)) end?.(); };
  });
}

/** In a component or an action: `run` with the box that scrolls `of`, and again when the page stands in another one, as the halves of the
    window can change it. What it gives ends it. */
export function inBox(of: () => Element | undefined, run: (box: HTMLElement | null) => (() => void) | void) {
  const page = here();
  $effect(() => { void page?.moved; return run(of()?.closest("main") ?? null); });
}

let free = false;
/** What several pages share, such as the clock, listens for all of them: it belongs to none. */
export function shared<T>(run: () => T): T {
  const was = free;
  free = true;
  try { return run(); } finally { free = was; }
}

/** The ears of a page outside itself, and its timers: on the window, the document and the box that scrolls it. Once, before the first page
    is built. It is done here for all pages, so that a new one need not think of it. */
export function gate() {
  const owner = () => (free ? undefined : here());
  const hears = (page: Kept, type: string, call: Ear["call"]) => {
    const ear: Ear = { page, type, call };
    page.ears.add(ear);
    return ear;
  };
  const events = EventTarget.prototype, add = events.addEventListener, off = events.removeEventListener;
  const outside = (at: EventTarget) => at === window || at === document || (at as Element).tagName === "MAIN";
  type Known = { at: EventTarget; key: string; ear: Ear; real: EventListener };
  const known = new WeakMap<object, Known[]>();
  const keyOf = (type: string, o?: boolean | EventListenerOptions) => `${type} ${typeof o === "object" ? !!o.capture : !!o}`;
  events.addEventListener = function (this: EventTarget | undefined, type, fn, o) {
    const at = this ?? window, page = fn && outside(at) ? owner() : undefined;
    if (!fn || !page) return add.call(at, type, fn, o);
    const call = (e?: Event) => (typeof fn === "function" ? fn.call(at, e!) : fn.handleEvent(e!));
    const ear = hears(page, type, call);
    const real = (e: Event) => { if (page.on) { if (leads(page, e)) return; if (!page.quiet || !KEYS.test(type)) call(e); } else if (!NOW.test(type)) ear.missed = e; };
    known.set(fn, [...(known.get(fn) ?? []), { at, key: keyOf(type, o), ear, real }]);
    add.call(at, type, real, o);
  };
  events.removeEventListener = function (this: EventTarget | undefined, type, fn, o) {
    const at = this ?? window, all = fn && outside(at) ? known.get(fn) : undefined, same = all?.filter((x) => x.at === at && x.key === keyOf(type, o)) ?? [];
    // Several pages can listen with one function. The page that asks loses its own; an effect that ends knows no page, then it is the one
    // that was dropped, or the one that shows: nothing ends in a page that waits.
    const page = owner(), mine = same.find((x) => x.ear.page === page) ?? same.find((x) => x.ear.page.gone) ?? same.find((x) => x.ear.page.on) ?? same[0];
    if (!fn || !all || !mine) return off.call(at, type, fn, o);
    known.set(fn, all.filter((x) => x !== mine));
    mine.ear.page.ears.delete(mine.ear);
    off.call(at, type, mine.real, o);
  };

  const every = window.setInterval, stop = window.clearInterval, timers = new Map<number, Ear>();
  window.setInterval = ((fn: TimerHandler, ms?: number, ...args: unknown[]) => {
    const page = typeof fn === "function" ? owner() : undefined;
    if (!page) return every(fn, ms, ...args);
    const ear = hears(page, "timer", () => (fn as (...a: unknown[]) => unknown)(...args));
    // While a page changes no timer of a page runs: it comes right after.
    let waits = false;
    const go = () => { waits = false; if (!timers.has(id)) return; if (page.on) ear.call(); else ear.missed = true; };
    const id = every(() => { if (!page.on || !moving()) go(); else if (!waits) { waits = true; whenStill(go); } }, ms);
    timers.set(id, ear);
    return id;
  }) as typeof window.setInterval;
  window.clearInterval = (id?: number) => {
    const ear = id === undefined ? undefined : timers.get(id);
    if (ear) { ear.page.ears.delete(ear); timers.delete(id!); }
    stop(id);
  };

  // A part that left the document has no size. Nobody wants to hear that: the page would lay itself out for a width of 0.
  const Real = window.ResizeObserver;
  window.ResizeObserver = class extends Real {
    constructor(tell: ResizeObserverCallback) {
      super((all, me) => { const seen = all.filter((e) => e.target.isConnected); if (seen.length) tell(seen, me); });
    }
  };
}
