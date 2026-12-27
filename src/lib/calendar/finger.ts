// A finger moves an event only after a hold, so a swipe over it still scrolls the page.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { atEdge, buzz } from "../ui/touch.ts";
const HOLD = 350;

/** Calls `held` when the finger rests on its spot. A move or a lift before that calls nothing. */
export function holdFirst(e: { pointerId: number; clientX: number; clientY: number }, held: () => void) {
  const { pointerId, clientX, clientY } = e;
  const off = () => {
    clearTimeout(timer);
    removeEventListener("pointermove", move);
    removeEventListener("pointerup", end);
    removeEventListener("pointercancel", end);
  };
  const move = (m: PointerEvent) => m.pointerId === pointerId && Math.hypot(m.clientX - clientX, m.clientY - clientY) > 8 && off();
  const end = (u: PointerEvent) => u.pointerId === pointerId && off();
  const timer = setTimeout(() => {
    off();
    buzz();
    held();
  }, HOLD);
  addEventListener("pointermove", move);
  addEventListener("pointerup", end);
  addEventListener("pointercancel", end);
}

/** A quick swipe across turns to the next or the last one. The side edges are Android's Back, up and down is the page's.
    `busy` is true while something else follows the finger. */
export function swipeAcross(node: EventTarget, o: { turn: (dir: 1 | -1) => void; busy?: () => boolean }) {
  let x = 0, y = 0, on = false;
  const start = (e: Event) => {
    const { touches } = e as TouchEvent;
    [x, y] = [touches[0].clientX, touches[0].clientY];
    on = touches.length === 1 && !atEdge(x);
  };
  const move = () => {
    if (o.busy?.()) on = false;
  };
  const end = (e: Event) => {
    const t = (e as TouchEvent).changedTouches[0];
    const [dx, dy] = [t.clientX - x, t.clientY - y];
    if (on && Math.abs(dx) > 60 && Math.abs(dx) > 2 * Math.abs(dy)) o.turn(dx < 0 ? 1 : -1);
    on = false;
  };
  const all = [["touchstart", start], ["touchmove", move], ["touchend", end]] as const;
  for (const [n, f] of all) node.addEventListener(n, f, { passive: true });
  return { destroy: () => all.forEach(([n, f]) => node.removeEventListener(n, f)) };
}

/** While `on()` is true a moving finger does not scroll the page. Call in an `$effect`; it returns the cleanup. */
export function keepStill(on: () => boolean) {
  const stop = (t: TouchEvent) => {
    if (on() && t.cancelable) t.preventDefault();
  };
  addEventListener("touchmove", stop, { passive: false });
  return () => removeEventListener("touchmove", stop);
}
