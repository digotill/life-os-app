import { afterSwap } from "$lib/motion";
import { inBox } from "$lib/shell/keep.svelte";

/** For the end of a long list: builds the rest a few rows at a time in quiet moments, as far as `AHEAD` below the view.
    So the page opens with one screen of rows, and a scroll finds them made: rows built in the middle of a scroll made it stutter.
    `ahead`: less for a page with several hundred large rows, so those far below are not there yet. */
export function grow(node: HTMLElement, to: (() => void) | { more: () => void; ahead: number }) {
  const { more, ahead } = typeof to === "function" ? { more: to, ahead: AHEAD } : to;
  inBox(() => node, (root) => {
    let near = false, wait = 0, here = true;
    const step = () => { wait = 0; if (near) { more(); next(); } };
    const next = () => { wait ||= requestIdleCallback(step, { timeout: 100 }); };
    const io = new IntersectionObserver((seen) => {
      near = !!seen.at(-1)?.isIntersecting;
      if (near) next();
    }, { root, rootMargin: `${ahead}px` });
    afterSwap().then(() => here && io.observe(node)); // the page is in its place first
    return () => { here = near = false; cancelIdleCallback(wait); io.disconnect(); };
  });
}
/** About 190 rows. */
const AHEAD = 12_000;
/** Rows a list starts with, and how many each step adds. */
export const FIRST = 14, STEP = 6;
