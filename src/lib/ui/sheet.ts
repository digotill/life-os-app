// A sheet from the bottom that follows the finger: `use:sheet={{ close, veil }}` on the sheet. Dragged down while its
// content is at the top, it comes with the finger; let go past a third or flick it down and `close` runs. The sheet's own
// CSS transition on `transform` finishes the move from where the finger left it. `veil`, the dark ground, fades with it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { flick } from "./dragscroll.ts";

/** Let go `dy` pixels down on a sheet `h` high at `v` pixels per millisecond: does it close? */
export const sheetGoes = (dy: number, v: number, h: number) => dy > 0 && (v > 0.4 || (v > -0.2 && dy > h / 3));

export function sheet(node: HTMLElement, o: { close: () => void; veil?: () => HTMLElement | undefined }) {
  let state: "" | "wait" | "drag" = "", x0 = 0, y0 = 0, dy = 0, dragged = false;
  let trail: [number, number][] = [];
  const scrolled = (t: Node | null) => { for (let p = t as HTMLElement | null; p && node.contains(p); p = p.parentElement) if (p.scrollTop > 0) return true; return false; };
  function start(x: number, y: number, t: EventTarget | null) { state = scrolled(t as Node) ? "" : "wait"; x0 = x; y0 = y; dy = 0; trail = []; dragged = false; }
  function move(x: number, y: number, time: number): boolean {
    if (!state) return false;
    if (state === "wait") {
      const mx = x - x0, my = y - y0;
      if (Math.abs(mx) < 8 && Math.abs(my) < 8) return false;
      if (my <= 0 || Math.abs(mx) > my) { state = ""; return false; } // a scroll or a sideways move
      state = "drag"; dragged = true; y0 = y; // from here, so it does not jump
    }
    dy = y - y0;
    trail.push([time, y]);
    if (trail.length > 8) trail.shift();
    node.style.transition = "none";
    node.style.transform = `translateY(${dy < 0 ? -Math.sqrt(-dy) : dy}px)`; // pulled up it gives a little and stops
    const v = o.veil?.();
    if (v) { v.style.transition = "none"; v.style.opacity = String(1 - Math.max(0, dy) / node.offsetHeight); }
    return true;
  }
  function end(time: number, mayClose = true) {
    const was = state;
    state = "";
    if (was !== "drag") return;
    const goes = mayClose && sheetGoes(dy, flick(trail, time), node.offsetHeight);
    for (const el of [node, o.veil?.()]) for (const p of ["transition", "transform", "opacity"]) el?.style.removeProperty(p);
    if (goes) o.close();
    setTimeout(() => (dragged = false)); // only the click that ends this drag is swallowed, not a later one by a key
  }
  const on: [string, (e: any) => void, boolean?][] = [
    ["touchstart", (e: TouchEvent) => (e.touches.length === 1 ? start(e.touches[0].clientX, e.touches[0].clientY, e.target) : end(e.timeStamp, false))], // a second finger puts it back, or it would stay where it was dragged
    ["touchmove", (e: TouchEvent) => { if (move(e.touches[0].clientX, e.touches[0].clientY, e.timeStamp)) e.preventDefault(); }],
    ["touchend", (e: TouchEvent) => end(e.timeStamp)],
    ["touchcancel", (e: TouchEvent) => end(e.timeStamp, false)],
    ["pointerdown", (e: PointerEvent) => { if (e.pointerType === "mouse" && e.button === 0) start(e.clientX, e.clientY, e.target); }],
    ["pointermove", (e: PointerEvent) => { if (e.pointerType !== "mouse") return; if (!(e.buttons & 1)) return end(e.timeStamp); if (move(e.clientX, e.clientY, e.timeStamp)) node.setPointerCapture(e.pointerId); }],
    ["pointerup", (e: PointerEvent) => { if (e.pointerType === "mouse") end(e.timeStamp); }],
    ["click", (e: Event) => { if (dragged) { e.preventDefault(); e.stopPropagation(); dragged = false; } }, true],
  ];
  for (const [n, f, capture] of on) node.addEventListener(n, f, { capture, passive: n !== "touchmove" && n !== "click" });
  return { destroy: () => { for (const [n, f, capture] of on) node.removeEventListener(n, f, { capture }); } };
}
