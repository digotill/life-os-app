// Warm up at start, always: the first change between areas stopped about 250 ms to draw its accent circle for the first
// time. So the circle is drawn once while the window idles, with only its empty corner in view (`data-warm` in the
// layout). No page change runs for it: one took every press while it ran.
import { wakeSound } from "$lib/delight";

const idle = (ms: number) => new Promise<void>((r) => (requestIdleCallback ? requestIdleCallback(() => r(), { timeout: ms }) : setTimeout(r, ms)));

/** Resolves once nobody has pressed, typed or turned the wheel for a second, and no change of the look is on its way. */
export async function quiet() {
  let last = performance.now();
  const note = () => (last = performance.now()), on = ["wheel", "pointerdown", "keydown"], how = { capture: true, passive: true };
  for (const e of on) addEventListener(e, note, how);
  while (performance.now() - last < 1000) {
    await new Promise((r) => setTimeout(r, 250));
    if (document.documentElement.dataset.recolor !== undefined) note();
  }
  for (const e of on) removeEventListener(e, note, how);
}

/** Call once after the first paint. */
export function warmUp(): () => void {
  let stop = false;
  const root = document.documentElement;
  const go = async () => {
    // Every face, also the ones with a few signs like "·" and "ã": one that came with a page laid the whole page out again in its change.
    await Promise.all([...document.fonts].map((f) => f.load().catch(() => {})));
    await idle(600);
    if (stop) return;
    root.dataset.warm = "";
    await new Promise((r) => setTimeout(r, 300)); // time to be drawn
    delete root.dataset.warm;
    await quiet(); // the sound output holds the whole window up for 150 to 350 ms while it opens: in a scroll that is a stop
    if (!stop) wakeSound();
  };
  const t = setTimeout(go, 1800);
  return () => { stop = true; clearTimeout(t); delete root.dataset.warm; };
}
