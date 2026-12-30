// On this day, in the Journal: this day in other years, from the journal and the photos. No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { between, plus } from "../plan-logic.ts";
// @ts-expect-error same
import { takenOn } from "../overview/morning-logic.ts";

type Shot = { name: string; game: string; mtime: number; path: string };
/** A day of another year. `ago`: how many years. `words`: something was written on it. */
export type Year<P extends Shot> = { date: string; ago: number; words: boolean; photos: P[] };
const NEAR = 3, STILL = /\.(jpe?g|png|webp|gif|avif|bmp|heic|heif)$/i;

/** One day for each year before this one, the newest first: this very day, else the nearest within three days, the one with words before one
    with photos alone. A photo counts only when its day is sure, a film never does. */
export function otherYears<P extends Shot>(written: { date: string }[], photos: P[], today: string): Year<P>[] {
  const days = new Map<string, { words: boolean; photos: P[] }>(), year = +today.slice(0, 4);
  const at = (d: string) => { let v = days.get(d); if (!v) days.set(d, (v = { words: false, photos: [] })); return v; };
  // The months these days can lie in: with 30,000 photos most go here.
  const months = new Set([-NEAR, 0, NEAR].map((n) => plus(today, n).slice(5, 7)));
  for (const w of written) if (months.has(w.date.slice(5, 7))) at(w.date).words = true;
  for (const p of photos) {
    if (!months.has(p.game.slice(5, 7)) || !STILL.test(p.path)) continue;
    const d = takenOn(p);
    if (d) at(d).photos.push(p);
  }
  const best = new Map<number, Year<P> & { off: number }>();
  for (const [date, v] of days) {
    // The days may lie over New Year: 30 December 2024 belongs to 2 January 2025.
    for (const y of [+date.slice(0, 4), +date.slice(0, 4) + 1, +date.slice(0, 4) - 1]) {
      const off = Math.abs(between(`${y}${today.slice(4)}`, date));
      if (y >= year || off > NEAR) continue;
      const was = best.get(y);
      if (!was || off < was.off || (off === was.off && +v.words > +was.words)) best.set(y, { date, ago: year - y, ...v, off });
      break;
    }
  }
  return [...best.values()].sort((a, b) => a.ago - b.ago).map(({ off: _, ...d }) => ({ ...d, photos: d.photos.sort((a, b) => a.mtime - b.mtime) }));
}

export const agoSays = (n: number) => (n === 1 ? "A year ago" : `${n} years ago`);
/** An earlier day as the card said it: "A year ago", also for a day near this one. Undefined when no whole number of years lies between. */
export function yearsAgo(date: string, today: string): string | undefined {
  const d = between(date, today), n = Math.round(d / 365.25);
  return n > 0 && Math.abs(d - n * 365.25) <= NEAR + 1 ? agoSays(n) : undefined;
}
