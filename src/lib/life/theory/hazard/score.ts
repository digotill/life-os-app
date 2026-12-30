// The points of a clip, as GOV.UK describes them: up to 5 for each developing hazard, more for a click right as it starts.
// A click at another time costs nothing. Clicking all the time or in a pattern gives 0 for the whole clip.
export type Window = { from: number; to: number };

/** The five equal parts of a window, with their points: 5 for the first, 1 for the last. */
export const parts = ({ from, to }: Window) => [5, 4, 3, 2, 1].map((points, i) => ({ points, from: from + ((to - from) * i) / 5, to: from + ((to - from) * (i + 1)) / 5 }));

/** The points for one hazard. The best click counts: that is the first one in the window. */
export function score(clicks: number[], hazard: Window): number {
  const hit = clicks.filter((t) => t >= hazard.from && t < hazard.to);
  if (!hit.length) return 0;
  return 5 - Math.min(4, Math.floor((5 * (Math.min(...hit) - hazard.from)) / (hazard.to - hazard.from) + 1e-9));
}

/** Clicking at everything, or like a clock. GOV.UK gives no numbers, so these are ours:
    more than 12 clicks in a clip, 7 within 3 seconds, or 5 in a row with even steps over at least 3 seconds. */
export function pattern(clicks: number[]): boolean {
  const c = [...clicks].sort((a, b) => a - b);
  if (c.length > 12) return true;
  for (let i = 6; i < c.length; i++) if (c[i] - c[i - 6] <= 3) return true;
  for (let i = 4; i < c.length; i++) {
    const gaps = [1, 2, 3, 4].map((k) => c[i - 4 + k] - c[i - 5 + k]), mid = (c[i] - c[i - 4]) / 4;
    if (mid * 4 >= 3 && gaps.every((g) => Math.abs(g - mid) <= mid * 0.15)) return true;
  }
  return false;
}

/** A whole clip: the points for each of its hazards. */
export function clipScore(clicks: number[], hazards: Window[]): { points: number[]; pattern: boolean } {
  const bad = pattern(clicks);
  return { points: hazards.map((h) => (bad ? 0 : score(clicks, h))), pattern: bad };
}

/** The pass mark of the real test: 44 of 75. */
export const PASS = 44 / 75;

/** Where a second lies on the line of a clip, 0 to 1. A hazard takes 4 of 30 seconds, too narrow to read, so on the line all hazards
    together get `room` of the width, and the rest of the clip shares what is left. */
export function onLine(t: number, length: number, hazards: Window[], room = 0.6): number {
  const inside = hazards.reduce((a, h) => a + h.to - h.from, 0), slow = room / inside, fast = (1 - room) / (length - inside);
  const c = Math.min(length, Math.max(0, t)), done = hazards.reduce((a, h) => a + Math.max(0, Math.min(c, h.to) - h.from), 0);
  return done * slow + (c - done) * fast;
}
