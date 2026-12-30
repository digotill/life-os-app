// A row that goes round (Shelf.svelte): its places stand in one long line, the first cover comes again after the last, and nothing ever
// jumps back. Only the places near the window are built. No Tauri or $lib imports, so `npm test` runs it.

/** So many times a row can go round to the right. Nobody gets there: at 24 covers it is over 200,000 px. */
export const LAPS = 50;

/** Whether a row is long enough to go round: no cover may stand in the window twice. */
export const goesRound = (n: number, step: number, width: number) => width > 0 && n > 1 && n * step >= width + step;

/** The places that are built, from and up to: what shows, and one window more at each side. At the very start only what is to the right. */
export function built(x: number, width: number, step: number, n: number): [number, number] {
  const from = Math.max(0, Math.floor((x - width) / step)), to = Math.min(n * LAPS, Math.ceil((x + 2 * width) / step) + 1);
  return x < 2 ? [0, Math.min(n, to)] : [from, to]; // it has not moved yet: no cover is there twice, for a finger and for a reader
}

/** The same place in the first round, so a row that is left far to the right begins near its start the next time. */
export const near0 = (x: number, step: number, n: number) => (n ? x % (n * step) : 0);

/** The place that a key leads to from place `i`: Home and End stay in the round that shows. */
export function placeFor(key: string, i: number, n: number): number | undefined {
  const lap = Math.floor(i / n) * n;
  const to = ({ ArrowLeft: i - 1, ArrowRight: i + 1, Home: lap, End: lap + n - 1 } as Record<string, number>)[key];
  return to === undefined ? undefined : Math.max(0, Math.min(n * LAPS - 1, to));
}
