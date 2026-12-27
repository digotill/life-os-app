// A full-screen picture, video or comic page under a finger: swipe left or right for the next, swipe down to close, two
// fingers to zoom and one to move the zoomed picture. Touch only: a mouse and keys work as before.
// The viewer carries the action; the element marked data-swipe inside it is what moves.
import { flushSync } from "svelte";
import { swipeEnd } from "./lib-logic";
import { flick } from "$lib/ui/dragscroll";
import { atEdge } from "$lib/ui/touch";

export type Swipe = {
  /** what is on show: when it changes, the picture is back at its own place and size */
  key: unknown;
  /** -1 is the one before, 1 the next */
  can: (dir: -1 | 1) => boolean;
  go: (dir: -1 | 1) => void;
  close: () => void;
  zoom?: boolean;
  /** it flies home from where the finger lets go (fly.ts): it does not slide out first */
  flies?: boolean;
};

const LOCK = 10; // px before the finger's way is known
const MOVE = "transform 220ms var(--ease-out), opacity 220ms var(--ease-out)";

export function swipeView(el: HTMLElement, o: Swipe) {
  const points = new Map<number, { x: number; y: number }>();
  let s = 1, tx = 0, ty = 0; // the picture's size and place
  let way: "" | "x" | "down" | "pan" | "pinch" | "none" = "";
  let x0 = 0, y0 = 0, bx = 0, by = 0, d0 = 1, s0 = 1, px = 0, py = 0, cx = 0, cy = 0, moved = false;
  let trail: [number, number][] = [], fall: [number, number][] = [];
  let timer: ReturnType<typeof setTimeout> | undefined, then: (() => void) | undefined;

  const what = () => el.querySelector<HTMLElement>("[data-swipe]");
  function put(smooth: boolean, fade = 1) {
    const w = what();
    if (!w) return;
    if (s > 1) w.dispatchEvent(new Event("zoomed")); // the picture in it gets sharper (BigPic)
    w.style.transition = smooth ? MOVE : "none";
    w.style.transform = s === 1 && !tx && !ty ? "" : `translate(${tx}px, ${ty}px) scale(${s})`;
    el.style.transition = smooth ? MOVE : "none";
    el.style.opacity = fade === 1 ? "" : String(fade);
  }
  const reset = () => { s = 1; tx = ty = 0; put(false); };
  /** How far a zoomed picture may move before its edge comes into the screen. */
  function hold() {
    const w = what();
    if (!w) return;
    const mx = Math.max(0, (w.offsetWidth * s - el.clientWidth) / 2), my = Math.max(0, (w.offsetHeight * s - el.clientHeight) / 2);
    tx = Math.max(-mx, Math.min(mx, tx));
    ty = Math.max(-my, Math.min(my, ty));
  }
  const two = () => { const [a, b] = [...points.values()]; return { d: Math.hypot(a.x - b.x, a.y - b.y) || 1, x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }; };
  /** An animation in flight ends now: a new finger does not wait for it. */
  function finish() {
    clearTimeout(timer);
    const run = then;
    then = undefined;
    run?.();
  }
  const later = (run: () => void) => { then = run; timer = setTimeout(finish, 220); };

  function down(e: PointerEvent) {
    if (e.isPrimary) moved = false; // a new press, also on a button of the bar: the click that a swipe ate never came
    if (e.pointerType !== "touch" || (e.target as Element).closest("input, textarea, select, header, .cap, [data-nohold]")) return;
    finish();
    if (e.isPrimary) points.clear();
    if (!points.size && atEdge(e.clientX)) return;
    points.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (points.size === 1) {
      way = ""; x0 = e.clientX; y0 = e.clientY; bx = tx; by = ty; trail = []; fall = [];
    } else {
      // Two fingers never turn the page. Where there is no zoom they do nothing.
      const w = o.zoom && points.size === 2 ? what() : null;
      if (!w) { if (way !== "pinch") { way = "none"; moved = true; tx = ty = 0; s = 1; put(true); } return; }
      const r = w.getBoundingClientRect(), m = two();
      way = "pinch"; moved = true; d0 = m.d; s0 = s;
      cx = r.left + r.width / 2 - tx; cy = r.top + r.height / 2 - ty; // the picture's middle, unmoved
      px = (m.x - cx - tx) / s; py = (m.y - cy - ty) / s; // the point of the picture between the fingers
      tx = m.x - cx - s * px; ty = m.y - cy - s * py;
    }
  }
  function move(e: PointerEvent) {
    if (!points.has(e.pointerId)) return;
    points.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (way === "pinch") {
      if (points.size < 2) return;
      const m = two();
      s = Math.max(0.85, Math.min(4.5, (s0 * m.d) / d0));
      tx = m.x - cx - s * px; ty = m.y - cy - s * py;
      return put(false);
    }
    const dx = e.clientX - x0, dy = e.clientY - y0;
    if (!way) {
      if (Math.hypot(dx, dy) < LOCK) return;
      moved = true;
      way = s > 1 ? "pan" : Math.abs(dx) > Math.abs(dy) ? "x" : dy > 0 ? "down" : "none";
      try { el.setPointerCapture(e.pointerId); } catch { /* a made-up pointer in a test */ }
    }
    trail.push([e.timeStamp, e.clientX]); fall.push([e.timeStamp, e.clientY]);
    if (trail.length > 8) { trail.shift(); fall.shift(); }
    if (way === "pan") { tx = bx + dx; ty = by + dy; hold(); put(false); }
    else if (way === "x") { tx = o.can(dx < 0 ? 1 : -1) ? dx : dx * 0.3; put(false); }
    else if (way === "down") { ty = Math.max(0, dy); s = 1 - Math.min(ty / 2000, 0.15); put(false, 1 - Math.min(ty / 500, 0.6)); }
  }
  function up(e: PointerEvent) {
    if (!points.delete(e.pointerId)) return;
    const lifted = e.type === "pointerup";
    if (way === "pinch") {
      if (s < 1.05) { s = 1; tx = ty = 0; } else { s = Math.min(s, 4); hold(); }
      put(true);
      // The finger that stays goes on moving the picture from here.
      const rest = [...points.values()][0];
      if (rest) { way = "pan"; x0 = rest.x; y0 = rest.y; bx = tx; by = ty; }
      return;
    }
    if (points.size) return;
    if (way === "x") {
      const dir = tx < 0 ? 1 : -1;
      const end = lifted && o.can(dir) && swipeEnd(tx, flick(trail, e.timeStamp), el.clientWidth * 0.25);
      if (!end) { tx = 0; put(true); }
      else {
        tx = -dir * el.clientWidth; put(true);
        later(() => {
          o.go(dir);
          flushSync();
          s = 1; ty = 0; tx = dir * el.clientWidth * 0.35; put(false);
          what()?.getBoundingClientRect(); // the start of the slide in is laid out before it moves
          tx = 0; put(true);
        });
      }
    } else if (way === "down") {
      if (lifted && swipeEnd(ty, flick(fall, e.timeStamp), 110)) { if (o.flies) o.close(); else { ty = el.clientHeight; put(true, 0); later(() => { o.close(); }); } }
      else { s = 1; tx = ty = 0; put(true); }
    }
    way = "";
  }
  // A swipe that ends on a button or the picture presses nothing.
  const click = (e: Event) => { if (moved) { moved = false; e.preventDefault(); e.stopPropagation(); } };

  el.style.touchAction = "none";
  const on = [["pointerdown", down], ["pointermove", move], ["pointerup", up], ["pointercancel", up], ["click", click]] as const;
  for (const [n, f] of on) el.addEventListener(n, f as EventListener, n === "click");
  return {
    update(next: Swipe) {
      const changed = next.key !== o.key;
      o = next;
      if (changed) reset();
    },
    destroy() { clearTimeout(timer); for (const [n, f] of on) el.removeEventListener(n, f as EventListener, n === "click"); },
  };
}
