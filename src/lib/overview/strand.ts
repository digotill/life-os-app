// The beads of a habit on the Habits page: a thread that hangs in bows, one bow for each week, with one bead for each day.
// No Tauri or $lib imports, so `npm test` runs it.

/** The width of a bow, and the height of the drawing, in the units of its SVG. */
export const BOW = 30, HIGH = 38, TAIL = 16;
/** Where the seven beads of a bow hang, from its left pin. */
const AT: [number, number][] = [[4.9, 6.2], [6.1, 16], [9.4, 25.2], [15, 32.8], [20.6, 25.2], [23.9, 16], [25.1, 6.2]];
const LOOP = "c3 .4 4.5 2.4 4.9 5c.5 4 .5 6.5 1.2 9.5c.8 3.3 1.9 6.2 3.3 9.2c1.5 3.2 3.3 7.6 5.6 7.6s4.1-4.4 5.6-7.6c1.4-3 2.5-5.9 3.3-9.2c.7-3 .7-5.5 1.2-9.5c.4-2.6 1.9-4.6 4.9-5";
const BARE = "q15 5 30 0"; // a week without beads: nothing pulls the thread down
const R = 4.4, HOLE = 3.3, PAID = 2; // a bead, the ring that a day without one leaves on the thread, and the small bead of a spare day
export const MOST = 25; // with the seven large ones 26 weeks

/** The weeks that find room before the last seven days, so that a bead never gets smaller than 6 px. */
export const bows = (px: number) => Math.max(1, Math.min(MOST, Math.floor((px - TAIL) / 26)));

/** The place of bead `i` in a strand. */
export const bead = (i: number): [number, number] => [Math.floor(i / 7) * BOW + AT[i % 7][0], AT[i % 7][1]];

/** The bead that is nearest to a point of the drawing. */
export function nearest(x: number, y: number, count: number): number {
  const k = Math.max(0, Math.min(Math.ceil(count / 7) - 1, Math.floor(x / BOW)));
  let best = 0, far = Infinity;
  AT.forEach(([bx, by], i) => { const d = (x - k * BOW - bx) ** 2 + (y - by) ** 2; if (k * 7 + i < count && d < far) { far = d; best = k * 7 + i; } });
  return best;
}

const round = ([x, y]: [number, number], r: number) => `M${(x - r).toFixed(1)} ${y}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0`;

/** A strand as four paths, so a row is four marks and not 175. Before the habit began the thread is bare, and almost straight. */
export function strand(days: string[], on: (day: string) => boolean, from: string, spare?: Set<string>) {
  let beads = "", rings = "", paid = "";
  days.forEach((d, i) => { if (on(d)) beads += round(bead(i), R); else if (spare?.has(d)) paid += round(bead(i), PAID); else if (from && d >= from) rings += round(bead(i), HOLE); });
  let thread = "M0 1.5";
  for (let k = 6; k < days.length; k += 7) thread += from && days[k] >= from ? LOOP : BARE;
  return { beads, rings, paid, thread: `${thread}q3 ${HIGH / 2 - 1.5} ${TAIL} ${HIGH / 2 - 1.5}` };
}

/** One word in place of a number, from the strength of each day since the first tick (`strengths` in plan-logic.ts). */
export const wordOf = (line: number[]) => (line.length < 14 ? "new" : line[line.length - 1] >= 60 ? "strong" : "coming");
