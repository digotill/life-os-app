// The sums behind fold.ts. No DOM, so node can test it.

/** One fold on its way: `e` px of it show, `v` is how fast that changes, in px a second. */
export type Go = { e: number; v: number };

/** `dt` seconds later, on the way to `to`: a calm spring that never goes past its place and keeps its speed when it turns round.
    `far`: how long the whole way is. A long one takes a little longer. */
export function go({ e, v }: Go, to: number, far: number, dt: number): Go {
  const w = 24 - 7 * Math.min(1, far / 1000), a = e - to, b = v + w * a, left = Math.exp(-w * dt);
  return { e: to + (a + b * dt) * left, v: (b - w * (a + b * dt)) * left };
}
export const stands = ({ e, v }: Go, to: number) => Math.abs(e - to) < 0.4 && Math.abs(v) < 40;

/** How far a part still is from where it stands when the fold is open. `d`: how far it goes in all. `seen`: how much of the fold is ever
    on the screen. What lies below that is not waited for, so a card of three windows opens as calmly as a low one. */
export const missing = (d: number, seen: number, e: number) => (d <= 0 ? 0 : d <= seen ? d * (1 - e / seen) : d - e);

/** How much of a part shows when the fold is uncovered as far down as `edge`. */
export const uncovered = (top: number, height: number, edge: number) => Math.max(0, Math.min(height, edge - top));
