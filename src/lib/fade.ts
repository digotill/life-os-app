// The volume curve for music fades. Pure, so `npm test` runs it.

/** The level at share `p` (0 to 1) of a fade from `from` to `to`. Squared, because loudness is heard on a curve:
 *  a straight line jumps at the quiet end and crawls at the loud end. A fade in starts slow; a fade out ends slow. */
export function fadeLevel(from: number, to: number, p: number, down: boolean) {
  const q = Math.min(1, Math.max(0, p));
  const k = down ? 1 - (1 - q) * (1 - q) : q * q;
  return from + (to - from) * k;
}
