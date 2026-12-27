// Hold a tile to start picking, then drag over others without lifting, with a finger or the left mouse button. Back over
// them takes them off. Near an edge the page keeps scrolling while the pointer rests there. Tiles carry data-n, their place.
import { flushSync } from "svelte";
import { edgeSpeed, scroller } from "$lib/ui/dragscroll";
import { phone } from "$lib/phone";
import { buzz } from "$lib/ui/touch";

const HOLD = 350; // ms
const SLOP = 8; // px: less is a shaky hold, more before the hold is a swipe or a mouse drag

export type HoldSelect = {
  /** picking is on already: a mouse drag then needs no wait */
  armed: () => boolean;
  /** starts at tile n; the function returned stretches the pick from there to tile m */
  begin: (n: number) => (m: number) => void;
  /** the pointer is up, or the drag was cut short */
  end?: () => void;
  /** the part of a tile a pick starts from, when it is not the whole tile: a mouse drag from there needs no wait */
  from?: string;
};

export function holdSelect(el: HTMLElement, o: HoldSelect) {
  let id: number | undefined, touch = false, moved = false, swallow = false;
  let from = -1, last = -1, x = 0, y = 0, x0 = 0, y0 = 0, frame = 0, then = 0;
  let extend: ((m: number) => void) | undefined;
  let tile: HTMLElement | undefined, target: EventTarget | undefined, pane: HTMLElement | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;

  // While picking, the finger's moves do not scroll. Set on the pressed element too: its events still reach it after the
  // grid has dropped it from the page.
  const block = (e: Event) => { if (extend && e.cancelable) e.preventDefault(); };

  /** Where the page is in sight, between the bars that float over it. */
  function edges(): [number, number] {
    const r = pane!.getBoundingClientRect(), s = getComputedStyle(pane!.querySelector(".page") ?? pane!);
    // On a phone the bar with the count sits at the bottom, over the tiles.
    const foot = pane!.querySelector<HTMLElement>("[data-foot]");
    const under = foot && getComputedStyle(foot).position === "fixed" ? foot.getBoundingClientRect().top : Infinity;
    return [r.top + Math.max(0, parseFloat(s.paddingTop) - 20), Math.min(r.bottom, under, innerHeight - (phone.current ? parseFloat(s.paddingBottom) : 0))];
  }
  function follow() {
    const [top, bottom] = edges(), r = el.getBoundingClientRect();
    const at = document.elementFromPoint(Math.max(r.left + 2, Math.min(r.right - 2, x)), Math.max(top + 4, Math.min(bottom - 4, y)))?.closest<HTMLElement>("[data-n]");
    if (at && el.contains(at) && +at.dataset.n! !== last) extend!((last = +at.dataset.n!));
  }
  function step(now: number) {
    frame = requestAnimationFrame(step);
    const dt = Math.min(50, now - then) / 1000;
    then = now;
    const v = moved ? edgeSpeed(y, ...edges()) : 0; // a hold near an edge scrolls nothing until the pointer has moved
    if (!v) return;
    pane!.scrollTop += v * dt;
    follow();
  }
  function start() {
    clearTimeout(timer);
    if (touch) buzz(); // the phone says the hold took
    pane = scroller(el) ?? document.documentElement;
    const was = tile!.getBoundingClientRect().top;
    extend = o.begin(from);
    extend((last = from));
    swallow = true;
    // A select bar that appears above the grid must not move the tile from under the pointer.
    flushSync();
    pane.scrollTop += tile!.getBoundingClientRect().top - was;
    try { el.setPointerCapture(id!); } catch { /* a made-up pointer in a test has nothing to capture */ }
    then = performance.now();
    frame = requestAnimationFrame(step);
  }
  function down(e: PointerEvent) {
    if (e.pointerType === "touch" && !e.isPrimary) { if (!extend) stop(); return; } // two fingers are not a hold
    stop();
    swallow = false;
    const on = e.target as Element, t = on.closest<HTMLElement>("[data-n]");
    if (e.button !== 0 || !t || on.closest("[data-nohold]") || (o.from && !on.closest(o.from))) return;
    id = e.pointerId; touch = e.pointerType === "touch"; tile = t; from = +t.dataset.n!;
    x = x0 = e.clientX; y = y0 = e.clientY; moved = false;
    target = on;
    target.addEventListener("touchmove", block, { passive: false });
    addEventListener("pointermove", move);
    addEventListener("pointerup", up);
    addEventListener("pointercancel", up);
    timer = setTimeout(start, HOLD);
  }
  function move(e: PointerEvent) {
    if (e.pointerId !== id) return;
    x = e.clientX; y = e.clientY;
    if (!touch && !(e.buttons & 1)) return stop();
    if (!moved && Math.hypot(x - x0, y - y0) > SLOP) {
      moved = true;
      if (!extend) {
        if (touch || !(o.from || o.armed())) return stop(); // a swipe: the page's to scroll
        start();
      }
    }
    if (extend && moved) follow();
  }
  const up = (e: PointerEvent) => { if (e.pointerId === id) stop(); };
  function stop() {
    clearTimeout(timer);
    cancelAnimationFrame(frame);
    target?.removeEventListener("touchmove", block);
    removeEventListener("pointermove", move);
    removeEventListener("pointerup", up);
    removeEventListener("pointercancel", up);
    const was = extend;
    id = extend = target = tile = undefined;
    if (!was) return;
    setTimeout(() => (swallow = false), 400); // the click of this press comes at once, or never
    o.end?.();
  }
  // The click that ends a hold or a drag opens nothing. A long press must not bring up the browser's own picture menu.
  const click = (e: Event) => { if (swallow) { swallow = false; e.preventDefault(); e.stopPropagation(); } };
  const menu = (e: Event) => { if (touch && id !== undefined) e.preventDefault(); };

  const drag = (e: Event) => e.preventDefault(); // a held picture is not carried off by the browser
  const on = [["pointerdown", down], ["contextmenu", menu], ["dragstart", drag], ["click", click, true], ["touchmove", block, { passive: false }]] as const;
  for (const [n, f, opt] of on) el.addEventListener(n, f as EventListener, opt);
  addEventListener("blur", stop);
  return { destroy: () => { stop(); removeEventListener("blur", stop); for (const [n, f, opt] of on) el.removeEventListener(n, f as EventListener, opt === true); } };
}
