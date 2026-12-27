// Waits until the page is still: not while he scrolls or for 300 ms after, and only in an idle slot with 12 ms left.
const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
let last = 0;
for (const e of ["scroll", "wheel", "touchmove"]) window.addEventListener(e, () => (last = performance.now()), { capture: true, passive: true });

export async function calm() {
  for (;;) {
    const wait = 300 - (performance.now() - last);
    if (wait > 0 || document.hidden) { await sleep(Math.max(wait, 200)); continue; }
    const left = await new Promise<number>((r) => ("requestIdleCallback" in window ? requestIdleCallback((d) => r(d.timeRemaining())) : setTimeout(() => r(50), 100)));
    if (left >= 12) return;
  }
}
