// The search and the buttons of a media page stand on the line of the tabs (media/Line.svelte), and the strip that moves the window lies over
// that line. So the strip begins where they end, measured: a fixed place was right for some of them only, and a press on the last button of
// Music moved the window.
import { untrack } from "svelte";
import { here, inBox } from "./keep.svelte";

/** Where they end, in px of the page. 0: this page has nothing on that line. */
export const line = $state({ end: 0 });

/** On the box around them. A page that is left stays built, and the next one may have such a box too: only the last one that said its end takes it back. */
export function onTabs(node: HTMLElement) {
  let mine = 0;
  const say = (end: number) => { if (line.end === mine || end) line.end = end; mine = end; };
  const look = () => {
    if (!node.isConnected) return;
    let x = node.offsetWidth;
    for (let e: HTMLElement | null = node; e && !e.classList.contains("stage"); e = e.offsetParent as HTMLElement | null) x += e.offsetLeft; // not by its box: a page that glides in is still beside its place
    say(node.offsetWidth && parseFloat(getComputedStyle(node).marginTop) < 0 ? x : 0); // lifted onto it by its CSS: not in a small window, and not in a half
  };
  const ro = new ResizeObserver(look);
  inBox(() => node, (box) => untrack(() => {
    if (!box) return;
    ro.observe(node);
    ro.observe(node.parentElement!); // in a wider window it stands further to the right
    look();
    return () => { ro.disconnect(); say(0); };
  }));
  // Back again: it says what it said, and the observer looks once the page is laid out. To measure here worked the whole new page out ahead of its turn, 8 to 17 ms.
  const off = here()?.leaves(() => { const was = mine; say(0); return () => say(was); });
  return { destroy: () => off?.() };
}
