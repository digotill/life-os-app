// When a picture breaks into signs: which sign goes when, how far it falls, and how large the signs are.
// No Tauri or $lib imports, so `npm test` runs it.
import type { Rect } from "./unfold";

export const FALL = 380, RISE = 300; // ms, at the speed Quick
export const GAP = 120, CLOSE = 240; // the others start to close the gap after that, and take so long
export const FEW = 6; // so many play at once
const MANY = 800; // pieces that move, all pictures together: more of them take too long
const LATE = 0.42; // the last sign goes at this part of the way
/** From the ones that cover much to the ones that cover little: a sign gets lighter as it falls. They are those of the wallpapers (idle/scenes.ts). */
export const SIGNS = ["#@8%0#", "0xo*O8", "+*xi=~", ":.,'-:"];

/** The size of one sign in a picture of w x h, when `n` play together, and how many hang together each way. The wallpapers have 8 x 11. */
export function signOf(w: number, h: number, n = 1) {
  const room = (w * h * n) / MANY / 88, k = room > 1.7 ? 2 : 1, s = Math.max(1, Math.sqrt(room) / k);
  return { w: 8 * s, h: 11 * s, k };
}

/** When each sign goes, 0 to LATE: the lower ones first, or they would fall over what still stands. No two neighbours go together. */
export function starts(cols: number, rows: number, chance: () => number = Math.random): Float32Array {
  const all = new Float32Array(cols * rows);
  for (let i = 0; i < all.length; i++) all[i] = LATE * (0.62 * (1 - Math.floor(i / cols) / rows) + 0.38 * chance());
  return all;
}
/** How far a sign is on its own way when the whole is at `x`: under 0 it still is part of the picture. */
export const own = (x: number, start: number) => (x - start) / (1 - LATE);
/** How much of its fall is done: slow first, as things that fall. */
export const fallen = (t: number) => 0.18 * t + 0.82 * t * t;
/** How much of it shows. */
export const shows = (t: number) => (t >= 1 ? 0 : 1 - t * t);

/** Two ways to write one place: the bin says `OneDrive/02_Files/a.jpg`, a wall has the whole path. */
const plain = (path: string) => path.replaceAll("\\", "/").toLowerCase();
export const samePlace = (path: string, put: string) => { const a = plain(path), b = plain(put); return a === b || a.endsWith(`/${b}`); };

/** How one that stays goes from its old place to the new one. Undefined when it did not move. */
export function shift(was: Rect, now: Rect): string | undefined {
  const x = was.left - now.left, y = was.top - now.top, sx = was.width / now.width, sy = was.height / now.height;
  if (Math.abs(x) < 0.5 && Math.abs(y) < 0.5 && Math.abs(sx - 1) < 0.005 && Math.abs(sy - 1) < 0.005) return;
  return `translate(${x.toFixed(2)}px, ${y.toFixed(2)}px) scale(${sx.toFixed(4)}, ${sy.toFixed(4)})`;
}
