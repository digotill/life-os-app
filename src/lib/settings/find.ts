// The search of Settings: only the rows with your words stay, each under its part. It works on what the page shows, so a new
// row needs no list of words. Types only, so `npm test` runs the first half.
// @ts-ignore node strips types, so the test needs the .ts extension
import { fold } from "../search-text.ts";

export const wordsOf = (q: string) => fold(q).split(/\s+/).filter(Boolean);
/** Every word, in the row or in the names it stands under: "clip key" finds the Clip row by its part "Capture" too. */
export const hit = (words: string[], text: string) => { const t = fold(text); return words.every((w) => t.includes(w)); };

const OUT = "data-out"; // hidden while you search, by a rule of the page

/** Hides what does not fit in one box of rows, and opens what holds a row that does. Returns how many rows stay. */
function sift(box: Element, words: string[], above: string): number {
  let n = 0;
  for (const el of box.children) {
    let here = 0;
    if (el instanceof HTMLDetailsElement) {
      here = sift(el.querySelector(".in")!, words, `${above} ${[...el.querySelectorAll(":scope > summary > :is(h2, .label, .line, .hint)")].map((n) => n.textContent).join(" ")}`);
      if (here) el.open = true;
    } else if (!el.matches("h3, [role=alert]")) here = +hit(words, `${above} ${el.textContent}`);
    el.toggleAttribute(OUT, !here);
    n += here;
  }
  return n;
}

/** Keeps the page on the words of `ask()`, also when rows come later. `count` hears how many rows stay, null without words.
    Without words all is back, and what the search opened is as it was. Call `look` after each change of the words. */
export function sifter(body: HTMLElement, ask: () => string, count: (n: number | null) => void) {
  let was: Map<HTMLDetailsElement, boolean> | null = null, frame = 0;
  const look = () => {
    const words = wordsOf(ask());
    if (words.length) {
      was ??= new Map([...body.querySelectorAll("details")].map((d) => [d, d.open]));
      count(sift(body, words, ""));
    } else if (was) {
      for (const el of body.querySelectorAll(`[${OUT}]`)) el.removeAttribute(OUT);
      for (const [d, open] of was) d.open = open;
      was = null;
      count(null);
    }
  };
  const later = new MutationObserver(() => { if (was) { cancelAnimationFrame(frame); frame = requestAnimationFrame(look); } });
  later.observe(body, { childList: true, subtree: true, characterData: true });
  return { look, stop: () => { cancelAnimationFrame(frame); later.disconnect(); } };
}
