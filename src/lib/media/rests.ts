// The rows of a wall that lie under the window are not laid out while their page comes back, only its first picture is. The browser itself
// lays out what is within a window and a half of what is seen, 1,000 parts in place of 300, and the page waited for that before it moved.
// Once the page stands they wake one after the other, with room between them, or right away with the first sign of a scroll.
import { afterSwap, swapDone } from "$lib/motion";
import { here } from "$lib/shell/keep.svelte";

const FIRST = 300, NEXT = 120; // ms: after the page stands, and between two rows. Each row draws its covers, 20 to 40 ms on the user's laptop
type Row = { row: HTMLElement; run: () => void };
let queue: Row[] = [], runs = false;
const pause = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
async function wake(one: Row) {
  queue.push(one);
  if (runs) return;
  runs = true;
  // He may scroll now. Heard from the start on: a short turn of the wheel is over before the page stands, and its rows stayed empty for a second.
  let asked = false, hear!: () => void;
  const heard = new Promise<void>((r) => (hear = r)), now = () => { asked = true; hear(); };
  const signs = ["wheel", "pointerdown", "keydown", "touchstart"], o = { capture: true, passive: true };
  for (const t of signs) addEventListener(t, now, o);
  await swapDone();
  addEventListener("scroll", now, o); // not before: the page itself goes back to its place while it moves
  await Promise.race([heard, pause(FIRST).then(afterSwap)]);
  while (queue.length && !asked) {
    queue.shift()!.run();
    await Promise.race([heard, pause(NEXT).then(afterSwap)]);
  }
  await swapDone(); // another page may be on its way by now
  // Those in sight at once. Then one with each picture, so the scroll goes on.
  const near = queue.filter(({ row }) => { const b = row.getBoundingClientRect(); return b.top < innerHeight && b.bottom > 0; });
  queue = queue.filter((q) => !near.includes(q));
  for (const { run } of near) run();
  while (queue.length) { await new Promise<void>((r) => { requestAnimationFrame(() => r()); setTimeout(r, 60); }); queue.shift()?.run(); }
  for (const t of [...signs, "scroll"]) removeEventListener(t, now, o);
  runs = false;
}

/** On a row with `content-visibility: auto`. Call it while its component is built: it asks which page it stands in. */
export function restsUnder() {
  const page = here();
  return (row: HTMLElement) => {
    let under = false, away = false;
    const eye = new IntersectionObserver((all) => { const e = all.at(-1)!; if (!away && e.rootBounds) under = e.boundingClientRect.top > e.rootBounds.bottom; });
    eye.observe(row);
    const off = page?.leaves(() => {
      away = true;
      if (under) row.style.contentVisibility = "hidden";
      return () => { away = false; if (under) void wake({ row, run: () => { if (!away) row.style.contentVisibility = ""; } }); };
    });
    return () => { eye.disconnect(); off?.(); };
  };
}
