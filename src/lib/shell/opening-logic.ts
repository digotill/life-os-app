// When the window opens with the greeting first. No Tauri or $lib imports, so node can test it.

/** A real start on Overview, on the laptop: no other page, no first launch, and not a window that was asked for by a notice. */
export const mayGreet = (o: { desk: boolean; phone: boolean; path: string; search: string; first: boolean }) => o.desk && !o.phone && !o.first && o.path === "/" && !o.search;

/** Lengths in ms at the speed Quick, as everywhere (lib/delight.ts plays them longer). Normal is 1.4 times: about 4 s in all (2026-12-26:
    slow and artsy). The words rise one after the other, the name is written, it stands for a moment, then it glides home while the page
    comes in round it. `gap`: from word to word. `last`: from the start of the glide to the last card in its place (app.css). */
export const GREET = { word: 460, gap: 120, name: 620, stand: 380, glide: 980, last: 1580 };
/** When the name starts, after so many words. */
export const nameAt = (words: number, g = GREET) => words * g.gap + 100;
/** How long the greeting is alone. */
export const alone = (words: number, g = GREET) => nameAt(words, g) + g.name + g.stand;
export const whole = (words = 2, g = GREET) => alone(words, g) + Math.max(g.glide, g.last);

/** The way from the middle of the window to the place on the page: the greeting is a little bigger while it stands alone. */
export const ALONE = 1.3;
export function way(alone: { left: number; top: number; height: number }, at: { left: number; top: number; height: number }) {
  const s = at.height / alone.height;
  return `translate(${at.left - alone.left}px, ${at.top - alone.top}px) scale(${s})`;
}
