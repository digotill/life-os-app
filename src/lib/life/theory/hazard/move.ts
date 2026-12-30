// How things move in a clip. Everything is a pure function of the second in the clip, so any picture of it can be drawn at any time.
// Metres and seconds. The road runs along s, x goes to the right from the middle of the road: the left side, ours, is below 0.

/** A value over time: [second, value], smooth between two of them, still before the first and after the last. */
export type Keys = number | [number, number][];
/** A speed over time: [second, metres a second], even steps between two of them. */
export type Speed = number | [number, number][];

const clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v));

export function key(k: Keys, t: number): number {
  if (typeof k === "number") return k;
  if (t <= k[0][0]) return k[0][1];
  for (let i = 1; i < k.length; i++) if (t < k[i][0]) {
    const [a, x] = k[i - 1], [b, y] = k[i], u = (t - a) / (b - a);
    return x + (y - x) * u * u * (3 - 2 * u);
  }
  return k[k.length - 1][1];
}

export function speed(k: Speed, t: number): number {
  if (typeof k === "number") return k;
  if (t <= k[0][0]) return k[0][1];
  for (let i = 1; i < k.length; i++) if (t < k[i][0]) return k[i - 1][1] + ((k[i][1] - k[i - 1][1]) * (t - k[i - 1][0])) / (k[i][0] - k[i - 1][0]);
  return k[k.length - 1][1];
}

/** The way done from second 0 to t. */
export function gone(k: Speed, t: number): number {
  if (typeof k === "number") return k * t;
  let sum = 0, at = 0, v = speed(k, 0);
  for (const [b, y] of k) {
    if (b <= at) continue;
    const end = Math.min(b, t);
    if (end <= at) return sum;
    const w = end === b ? y : speed(k, end);
    sum += ((v + w) / 2) * (end - at);
    at = end; v = w;
  }
  return sum + (t > at ? v * (t - at) : t < 0 ? speed(k, 0) * t : 0);
}

type Dot = [number, number]; // x, s
type Line = { p: Dot[]; len: number[] };
const lines = new WeakMap<Dot[], Line>();

const ROUND = 5;
/** The corners of a way made round, 5 m before and after each at most, and how far each point is along it. */
function smooth(way: Dot[]): Line {
  const known = lines.get(way);
  if (known) return known;
  const p: Dot[] = [way[0]], to = (a: Dot, b: Dot): Dot => { const l = Math.hypot(b[0] - a[0], b[1] - a[1]), u = Math.min(ROUND, l / 2) / l; return [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]; };
  for (let i = 1; i < way.length - 1; i++) {
    const c = way[i], a = to(c, way[i - 1]), b = to(c, way[i + 1]);
    for (let k = 0; k <= 8; k++) { const u = k / 8, q = 1 - u; p.push([a[0] * q * q + c[0] * 2 * u * q + b[0] * u * u, a[1] * q * q + c[1] * 2 * u * q + b[1] * u * u]); }
  }
  p.push(way[way.length - 1]);
  const len = [0];
  for (let i = 1; i < p.length; i++) len.push(len[i - 1] + Math.hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]));
  const line = { p, len };
  lines.set(way, line);
  return line;
}

/** The point `d` metres along a way. Before its start and after its end it goes straight on. */
export function along(way: Dot[], d: number): Dot {
  const { p, len } = smooth(way);
  let i = 1;
  while (i < p.length - 1 && len[i] < d) i++;
  const a = p[i - 1], b = p[i], u = (d - len[i - 1]) / (len[i] - len[i - 1] || 1);
  return [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
}

export type Place = { x: number; s: number; yaw: number; v: number; d: number };

/** Where something stands at second t. `base` is the room between its wheels: the rear ones follow the front ones, so it turns as a car does. */
export function place(way: Dot[], go: Speed, start: number, base: number, t: number): Place {
  const d = start + gone(go, t), a = along(way, d - base / 2), b = along(way, d + base / 2);
  return { x: (a[0] + b[0]) / 2, s: (a[1] + b[1]) / 2, yaw: Math.atan2(b[0] - a[0], b[1] - a[1]), v: speed(go, t), d };
}

/** True while it brakes, or stands after it did. */
export const brakes = (go: Speed, t: number) => typeof go !== "number" && (speed(go, t) < 0.2 ? gone(go, t) > 1 : speed(go, t + 0.05) < speed(go, t - 0.05) - 0.06);

/** A bend: the road turns by k (one over its radius, plus is right) between two places. */
export type Bend = { from: number; to: number; k: number };
const SOFT = [-9, -3, 3, 9]; // a wheel is turned slowly: the bend comes in four steps
const turn = (s: number, a: number, b: number): [number, number] => (s < a ? [0, 0] : s < b ? [((s - a) * (s - a)) / 2, s - a] : [((b - a) * (b - a)) / 2 + (b - a) * (s - b), b - a]);

/** How far the road has gone to the side at s, and how much it points there. */
export function side(bends: Bend[], s: number): [number, number] {
  let x = 0, h = 0;
  for (const b of bends) for (const o of SOFT) { const [p, q] = turn(s, b.from + o, b.to + o); x += (b.k / 4) * p; h += (b.k / 4) * q; }
  return [x, h];
}

/** An even number of 0 to 1 out of any number: the same picture each time. */
export const luck = (n: number) => { const v = Math.sin(n * 127.1 + 311.7) * 43758.5453; return v - Math.floor(v); };
export { clamp };
