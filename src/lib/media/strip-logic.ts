// Pure helpers for the long strip of the reader. No Tauri or $lib imports, so `npm test` runs it.

/** A page this many times as tall as wide is a piece of a strip, not a page. */
export const isTall = (w: number, h: number) => w > 0 && h / w > 2.2;
/** The pages that hold a picture while `at` is in front: one before and three after. */
export const near = (at: number, count: number) => [at, at + 1, at - 1, at + 2, at + 3].filter((n) => n >= 0 && n < count);
/** The page that lies under a height of the strip. `tops` are where the pages begin. */
export function pageUnder(tops: number[], y: number) {
  let n = 0;
  while (n + 1 < tops.length && tops[n + 1] <= y) n++;
  return n;
}
/** How each series is read, by its name, as kept in localStorage: true is a strip, false is pages. */
export function kept(text: string | null): Record<string, boolean> {
  try { const v = JSON.parse(text ?? "{}"); return v && typeof v === "object" && !Array.isArray(v) ? v : {}; } catch { return {}; }
}
