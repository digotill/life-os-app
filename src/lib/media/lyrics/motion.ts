// How each letter moves. All of it is a count from the second of the song alone: a pause, a jump in the song or a late picture never leaves a
// letter in a wrong place. No DOM, so `npm test` runs it.
import type { Line, Meaning, Word } from "./words";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { chance } from "./words.ts";

/** A letter where it rests: its middle, from the left end of the base line of its word. `i` in its word of `n`. `r`: four numbers that are its own. */
export type Letter = { word: Word; x: number; y: number; size: number; i: number; n: number; /** the middle of its word */ cx: number; cy: number; r: number[] };
/** What it looks like now. `lod`: how soft. `fx`, `amount`: what the shader does with it. `split`: how far its two halves are apart. */
export type Pose = { x: number; y: number; sx: number; sy: number; turn: number; alpha: number; lod: number; lit: number; fx: number; amount: number; split: number };
export type Way = "right" | "tilt" | "up" | "through" | "fade";

export const FX: Partial<Record<Meaning, number>> = { fire: 1, cold: 2, shine: 3, water: 4 };

const { sin, cos, exp, max, min, PI, sqrt } = Math;
export const smooth = (x: number) => { x = min(1, max(0, x)); return x * x * (3 - 2 * x); };
/** From 1 to 0 with a little too far: what comes in with speed and stands. */
const land = (u: number) => { if (u <= 0) return 1; const e = u > 1.6 ? 0 : exp(-5.6 * u) * cos(4.6 * u); return e < 0 ? e * 0.3 : e; };
/** A fall of `d` to the floor that jumps twice, at `t` seconds: how far it has come. */
export function drop(d: number, g: number, t: number): number {
  if (t <= 0 || d <= 0) return 0;
  let v = 0, at = sqrt((2 * d) / g);
  if (t < at) return 0.5 * g * t * t;
  t -= at; v = g * at;
  for (const back of [0.34, 0.13]) { const u = v * back, long = (2 * u) / g; if (t < long) return d - (u * t - 0.5 * g * t * t); t -= long; }
  return d;
}

/** How the words of a line come. */
export function wayOf(l: Line): Way {
  if (l.name) return "fade";
  if (l.words.some((w) => w.mean === "loud")) return "through";
  const c = chance(l.words.map((w) => w.text).join(" "), 9);
  return c < 0.5 ? "right" : c < 0.72 ? "tilt" : c < 0.86 ? "up" : "through";
}

const p0 = (): Pose => ({ x: 0, y: 0, sx: 1, sy: 1, turn: 0, alpha: 1, lod: 0, lit: 0, fx: 0, amount: 0, split: 0 });

/** One letter at the second `t`. `calm`: words only come and go softly. */
export function pose(k: Letter, l: Line, t: number, way: Way, calm: boolean, out: Pose = p0()): Pose {
  const { word: w, size, r } = k, m = calm ? undefined : w.mean;
  Object.assign(out, { x: k.x, y: k.y, sx: 1, sy: 1, turn: 0, alpha: 1, lod: 0, lit: 0, fx: 0, amount: 0, split: 0 });
  const since = t - w.at + (!l.name && w === l.words[0] ? 0.16 : 0); // the first word is there when the camera comes
  out.lit = l.name || (!calm && (w.mean === "cold" || w.mean === "fire")) ? 0 : 1 - smooth((since - 0.12) / 0.3);

  // It comes.
  const quick = min(1, max(0.62, 1.12 - l.pace * 0.1)), step = min(0.03, (0.22 * max(0.2, w.last - w.at)) / k.n);
  if (calm || way === "fade") {
    const u = smooth((since + 0.25 - k.i * step) / 0.7);
    out.alpha = u; out.lod = (1 - u) * 3; out.y += (1 - u) * size * 0.12;
  } else if (m === "whisper") {
    const u = smooth((since + 0.2 - k.i * 0.05) / 0.9);
    out.alpha = u * 0.92; out.lod = (1 - u) * 4.4 + 0.5 * max(0, sin(t * 1.3 + k.i)); out.x += (1 - u) * size * 0.5;
    out.y += sin(t * 1.1 + k.i * 0.7) * size * 0.012;
  } else if (m === "slow") {
    const u = 1 - (1 - min(1, max(0, (since + 0.28 - k.i * 0.08) / 1.9))) ** 3;
    out.x += (1 - u) * size * 0.7 + (1 - u) * (k.x - k.cx) * 0.22; out.alpha = smooth(u * 2.4); out.turn = (1 - u) * 0.14;
    out.x += (k.x - k.cx) * 0.1 * smooth((since - 0.3) / 3);
  } else if (m === "loud" || way === "through") {
    const e = land((since + 0.13) / (0.42 * quick)), big = m === "loud" ? 2.4 : 0.9;
    const z = 1 + e * big;
    out.x = k.cx + (k.x - k.cx) * z; out.y = k.cy + (k.y - k.cy) * z; out.sx = out.sy = z;
    out.alpha = smooth((since + 0.13) / 0.1); out.lod = max(0, e) * 3.6;
  } else if (way === "up") {
    const e = land((since + 0.2 - k.i * step) / (0.6 * quick));
    out.y += e * size * 0.95; out.turn = e * (r[0] - 0.3) * 0.9; out.alpha = smooth((since + 0.2 - k.i * step) / 0.16); out.sy = 1 + max(0, e) * 0.5;
  } else if (way === "tilt") {
    // The whole word drops in, leaning, and snaps straight.
    const e = land((since + 0.18) / (0.5 * quick)), a = (r[3] < 2 ? (w.text.length % 2 ? 1 : -1) : 1) * e * 0.34, dx = k.x - k.cx, dy = k.y - k.cy;
    out.x = k.cx + dx * cos(a) - dy * sin(a) + e * size * 0.25; out.y = k.cy + dx * sin(a) + dy * cos(a) - e * size * 0.5; out.turn = a; out.alpha = smooth((since + 0.18) / 0.16) * (1 - 0.45 * max(0, e));
  } else {
    const e = land((since + 0.24 - k.i * step) / (0.62 * quick));
    out.x += e * size * 3.2; out.y += e * (1 - e) * size * (r[1] < 0.5 ? -1.1 : 0.9) + e * (k.i - k.n / 2) * size * 0.05;
    out.turn = -e * 0.42; out.sx = 1 + max(0, e) * 0.35; out.alpha = smooth((since + 0.24 - k.i * step) / 0.12);
  }

  // It does what it says.
  const said = max(0, since), held = m ? smooth(since / 0.09) * (0.16 + 0.84 * exp(-max(0, t - w.last) / 0.9)) : 0;
  if (m === "shake") {
    out.x += size * 0.055 * held * (sin(49 * t + k.i * 2.1) + 0.6 * sin(73 * t + k.i * 5.3));
    out.y += size * 0.05 * held * (sin(61 * t + k.i * 3.7) + 0.5 * sin(37 * t + k.i));
    out.turn += 0.1 * held * sin(55 * t + k.i * 4.1);
  } else if (m === "fall") {
    const wait = 0.3 + (r[2] * 0.6 + (k.i * 0.4) / k.n) * 0.3, tau = since - wait, d = size * 0.62, g = size * 9;
    const far = drop(d, g, tau), done = d ? far / d : 0;
    out.turn += (r[3] < 0.5 ? -1 : 1) * (smooth((tau + 0.22) / 0.25) * 0.16 + done * (0.35 + r[0] * 1.1)); // it hangs by one corner first
    out.y += far; out.x += done * (r[1] - 0.5) * size * 0.5;
  } else if (m === "fly") {
    const u = smooth((since - 0.15 - k.i * 0.05) / 1.1), a = 2.7 * t + k.i * 0.75;
    out.y -= u * size * (0.12 + 0.085 * sin(a)); out.turn += u * 0.13 * cos(a); out.sx *= 1 - u * 0.16 * (0.5 + 0.5 * sin(2 * a + 1));
  } else if (m === "break") {
    const tau = said - 0.16;
    if (tau > 0) { out.split = 1 - exp(-7 * tau) + tau * 0.05; out.x += (r[0] - 0.5) * size * 0.09 * out.split; out.turn += (r[1] - 0.5) * 0.2 * out.split; }
  } else if (m === "heart") {
    const ph = (said * 1.15) % 1, z = 1 + (0.4 + 0.6 * held) * 0.085 * (exp(-(((ph - 0.08) / 0.055) ** 2)) + 0.62 * exp(-(((ph - 0.3) / 0.07) ** 2))) * smooth(since / 0.1);
    out.x = k.cx + (out.x - k.cx) * z; out.y = k.cy + (out.y - k.cy) * z; out.sx *= z; out.sy *= z;
  } else if (m === "spin") {
    const u = smooth((since - 0.1 - k.i * 0.06) / 0.95), after = smooth((since - 1.1) / 0.6);
    out.sx *= cos(2 * PI * u) * (1 - after * 0.12 * (0.5 + 0.5 * sin(3 * t + k.i * 0.8))); out.y -= sin(PI * u) * size * 0.14;
  } else if (m === "cold") {
    out.x += size * 0.007 * held * sin(83 * t + k.i * 2.6); out.amount = smooth((since - 0.05) / 1.3);
  } else if (m === "fire") out.amount = smooth((since + 0.05) / 0.5);
  else if (m === "shine") out.amount = smooth(since / 0.3);
  else if (m === "water") { out.amount = smooth(since / 0.4); out.y += size * 0.05 * out.amount * sin(2.1 * t + k.x / size); }
  out.fx = (m && FX[m]) ?? 0;

  // What is held for long gets wider while it is sung.
  const long = w.last - w.at;
  if (!calm && !l.name && long > 1.05 && m !== "slow") out.x += (k.x - k.cx) * min(0.14, long * 0.05) * smooth(since / long);

  // A whispered word makes the others quiet.
  if (!calm) for (const o of l.words) {
    if (o === w || o.mean !== "whisper") continue;
    const tau = t - o.at;
    out.alpha *= 1 - 0.62 * smooth((tau + 0.2) / 0.4) * (1 - smooth((t - o.last - 0.2) / 0.8));
  }
  return out;
}
