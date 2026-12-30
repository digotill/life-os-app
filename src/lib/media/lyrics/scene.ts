// Where the words of a line stand in the world of Music > Lyrics, and the way the camera takes past them. Nothing is wiped away: a line
// stays where it is, and the next one lies beside it, larger or smaller, turned, or inside the hole of a letter. No DOM: the stage gives
// `Tools`, so `npm test` runs it. Lengths in the size of a plain word of the line, down is more.
import type { Line, Word } from "./words";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { chance } from "./words.ts";

export type Face = { kind: "heavy" | "soft"; wide: number; weight: number };
export const WIDTHS = ["extra-condensed", "condensed", "semi-condensed", "normal", "semi-expanded", "expanded"];
export type Hole = { x: number; y: number; r: number; /** which letter */ k?: number };
export type Tools = {
  /** The width of a text at a size of 1. */
  measure: (text: string, face: Face) => number;
  /** The largest round hole in a text, such as the one of an "o": its middle from the left end of the base line, at a size of 1. */
  hole: (text: string, face: Face) => Hole | undefined;
};
/** `x`, `y`: the left end of the word on its base line. `turn`: which way it runs. */
export type Spot = { word: Word; text: string; face: Face; x: number; y: number; size: number; w: number; turn: number; look: "ink" | "key" | "edge" };
/** From the second `at` on, in `dur` seconds, the camera goes to where it sees `w` x `h` round `x`, `y`. `hop`: how far it steps back on the way. */
export type View = { at: number; dur: number; x: number; y: number; w: number; h: number; a: number; hop: number };
export type Kind = "stack" | "poster" | "giant" | "alone" | "path" | "corner" | "wheel";
export type Scene = { kind: Kind; spots: Spot[]; views: View[]; box: [number, number, number, number] };
/** Puts one thing into another: moved, turned and made larger. */
export type Put = { x: number; y: number; a: number; s: number };

const { cos, sin, max, min, PI, hypot } = Math;
export const put = (p: Put, q: Put): Put => ({ x: p.x + p.s * (q.x * cos(p.a) - q.y * sin(p.a)), y: p.y + p.s * (q.x * sin(p.a) + q.y * cos(p.a)), a: p.a + q.a, s: p.s * q.s });
export const back = (p: Put): Put => ({ x: -(p.x * cos(p.a) + p.y * sin(p.a)) / p.s, y: (p.x * sin(p.a) - p.y * cos(p.a)) / p.s, a: -p.a, s: 1 / p.s });

const seedOf = (l: Line) => l.words.map((w) => w.text).join(" ");
/** The word that carries the line: one that does what it says, or the longest one, rather late than early. */
export function keyOf(l: Line): number {
  let best = 0, top = -1;
  l.words.forEach((w, i) => { const v = (w.mean ? 9 : 0) + (w.small ? 0 : 4) + min(9, w.text.length) * 0.5 + (i / l.words.length) * 3; if (v >= top) { top = v; best = i; } });
  return best;
}

/** How a line stands. Never the same way twice in a row. */
export function kindsOf(lines: Line[], only?: Kind[]): Kind[] {
  const out: Kind[] = [];
  lines.forEach((l, i) => {
    const n = l.words.length, k = keyOf(l), seed = seedOf(l) + i, can: [Kind, number][] = l.name || n === 1 ? [["poster", 1]] : [
      ["stack", n <= 6 ? 1 : 0.3], ["poster", n > 2 ? 0.8 : 0.4], ["giant", k > 0 && k >= n - 2 && l.words[k].text.length > 2 ? 1.5 : 0], ["alone", n <= 4 && l.pace < 2.6 ? 1.1 : 0],
      ["path", 1.2], ["corner", n >= 4 ? 0.8 : 0], ["wheel", n >= 4 ? 0.8 : 0],
    ];
    const free = can.filter(([v, w]) => w > 0 && (!only || only.includes(v))), use = free.filter(([v]) => v !== out[i - 1] && (v !== out[i - 2] || free.length < 4)), from = use.length ? use : free.length ? free : ([["poster", 1]] as [Kind, number][]);
    let left = chance(seed, 11) * from.reduce((s, v) => s + v[1], 0);
    out.push((from.find((v) => (left -= v[1]) < 0) ?? from[0])[0]);
  });
  return out;
}

/** What the camera sees: `h` of the world from top to bottom, round `x`, `y`, turned by `a`. */
export type Cam = { x: number; y: number; a: number; h: number };
/** So much of the picture is for words, in parts of its height from the middle up and down, and of its whole width: the tabs lie over the top, the song and its buttons over the foot. */
export type Rim = { up: number; down: number; wide: number; /** the part of the width that the menu covers at the left */ left?: number };
export const RIM: Rim = { up: 0.41, down: 0.35, wide: 0.93 };
/** The four corners of a word, with some room for the way its letters move. */
export const cornersOf = (s: Spot): [number, number][] => {
  const p = { x: s.x, y: s.y, a: s.turn, s: 1 }, more = s.w * 0.04 + s.size * 0.08;
  return [[-more, 0.24], [s.w + more, 0.24], [-more, -0.8], [s.w + more, -0.8]].map(([x, y]) => { const q = put(p, { x, y: y * s.size, a: 0, s: 1 }); return [q.x, q.y]; });
};
/** The same camera, moved and stepped back no more than it takes to have all `points` whole in sight. */
export function hold<C extends Cam>(c: C, points: [number, number][], shape: number, { up, down, wide, left = 0 }: Rim = RIM): C {
  let l = Infinity, r = -Infinity, t = Infinity, b = -Infinity;
  const co = cos(c.a), si = sin(c.a);
  for (const [x, y] of points) { const u = (x - c.x) * co + (y - c.y) * si, v = (y - c.y) * co - (x - c.x) * si; l = min(l, u); r = max(r, u); t = min(t, v); b = max(b, v); }
  const h = max(c.h, (r - l) / (shape * (wide - left)), (b - t) / (up + down)), side = (h * shape * wide) / 2, first = h * shape * left - side;
  const du = l < first ? l - first : r > side ? r - side : 0, dv = t < -up * h ? t + up * h : b > down * h ? b - down * h : 0;
  return { ...c, x: c.x + du * co - dv * si, y: c.y + du * si + dv * co, h };
}
/** How large the smallest word is in the widest view, in parts of the height. A small word such as "the" may be smaller. */
export const legible = (s: Scene) => min(...s.spots.map((p) => p.size * (p.word.small ? 1.4 : 1))) / max(...s.views.map((v) => v.h));

const HIGH = 0.72;
export function sceneOf(l: Line, kind: Kind, shape: number, { measure }: Tools, calm = false, rim = RIM): Scene {
  const seed = seedOf(l), n = l.words.length, key = keyOf(l), c = (k: number) => chance(seed, 40 + k), spots: Spot[] = [], views: View[] = [];
  const mean = l.words[key].mean, voice = mean === "whisper" || mean === "slow" ? 3 : mean && mean !== "water" && mean !== "heart" ? (c(0) < 0.6 ? 0 : 1) : [0, 0, 0, 1, 1, 2, 2, 3][Math.floor(c(0) * 8)];
  // One family of letters for a line: strong capitals, strong small letters, wide thin capitals, or italics.
  const face: Face = [{ kind: "heavy", wide: 3 + Math.floor(c(1) * 3), weight: 850 }, { kind: "heavy", wide: 3, weight: 800 }, { kind: "heavy", wide: 5, weight: 380 }, { kind: "soft", wide: 3, weight: 400 }][voice] as Face;
  const other: Face = voice === 3 ? { kind: "heavy", wide: 4, weight: 850 } : { kind: "soft", wide: 3, weight: 400 };
  const caps = (f: Face) => f.kind === "heavy" && (voice !== 1 || f !== face);
  const text = (i: number, f: Face) => (caps(f) ? l.words[i].text.toLocaleUpperCase() : voice === 1 && f === face ? l.words[i].text.toLocaleLowerCase() : l.words[i].text);
  const lay = (i: number, size: number, x: number, y: number, turn = 0, f = face, edge = false): Spot => {
    const t = text(i, f), s: Spot = { word: l.words[i], text: t, face: f, x, y, size, turn, w: measure(t, f) * size, look: i === key && !l.name ? "key" : edge ? "edge" : "ink" };
    spots.push(s);
    return s;
  };
  const wide = (i: number, f = face) => measure(text(i, f), f), GAP = 0.28;
  const at = (i: number) => l.words[i].at - 0.26, lasts = (i: number) => max(0.4, min(0.85, 1.4 * ((l.words[i + 1]?.at ?? l.to) - l.words[i].at)));
  const see = (i: number, x: number, y: number, w: number, h: number, a = 0, more: Partial<View> = {}) => views.push({ at: at(i), dur: lasts(i), x, y, w, h, a, hop: 0, ...more });

  if (kind === "stack") {
    // One word in each row, and large steps from one size to the next.
    const sizes = l.words.map((w, i) => (i === key ? min(3.4, max(1.7, 6.4 / wide(i))) : w.small ? 0.62 : c(i + 5) < 0.3 ? 0.66 : 1.05)), side = c(2) < 0.7 ? 0 : 1, most = max(...l.words.map((_, i) => wide(i) * sizes[i]));
    let y = 0;
    l.words.forEach((w, i) => {
      const f = w.small && c(i + 20) < 0.4 ? other : face, size = sizes[i];
      y += size * HIGH + (i ? 0.2 : 0);
      const s = lay(i, size, side ? most - wide(i, f) * size : 0, y, 0, f, !w.small && size < 0.8), top = i > 2 ? spots[i - 2].y - spots[i - 2].size : -0.8;
      if (/[gjpqy]/.test(s.text)) y += size * 0.17;
      const h = max(2.6, (y - top) * 1.5);
      see(i, (side ? most - s.w / 2 : s.w / 2) + (side ? -1 : 1) * h * 0.16, (top + y) / 2 + h * 0.04, s.w * 1.35, h);
    });
  } else if (kind === "poster") {
    // Rows of one width. The key word has its own.
    const W = 6.4, long = (r: number[]) => r.reduce((s, i) => s + wide(i) + GAP, -GAP), sizeOf = (r: number[]) => min(r.includes(key) ? 4 : 2.2, W / long(r));
    const cut = (most: number) => {
      const rows: number[][] = [[]];
      l.words.forEach((w, i) => { const r = rows.at(-1)!; if (r.length && (i === key || r.includes(key) || long(r) + GAP + wide(i) > max(most, wide(key)) * (w.small ? 1.5 : 1.1))) rows.push([i]); else r.push(i); });
      return rows;
    };
    // Short rows for a narrow stage, long ones for a low one: whatever gives the largest letters.
    const large = (rows: number[][]) => min(...rows.map(sizeOf)) / max(rows.reduce((s, r) => s + sizeOf(r) * HIGH + 0.3, 0) / (rim.up + rim.down), W / (shape * rim.wide));
    const rows = [3.2, 2, 5, 8].map(cut).reduce((a, b) => (large(b) > large(a) * 1.05 ? b : a));
    let y = 0;
    for (const r of rows) {
      const all = long(r), size = sizeOf(r);
      y += size * HIGH + (y ? 0.24 : 0);
      let x = c(3) < 0.6 ? 0 : (W - all * size) / 2;
      for (const i of r) x += lay(i, size, x, y).w + GAP * size;
      if (r.some((i) => /[gjpqyQ,;]/.test(text(i, face)))) y += size * 0.16;
    }
    const high = y, broad = max(...spots.map((s) => s.x + s.w));
    if (l.name || calm) see(0, broad / 2, high / 2, broad * 1.2, high * 1.4);
    else l.words.forEach((_, i) => { const low = spots[i].y + 0.12, all = spots.slice(0, i + 1), left = min(...all.map((s) => s.x)), right = max(...all.map((s) => s.x + s.w)); see(i, (left + right) / 2, low / 2, max(3, right - left) * 1.2, max(2.3, low * 1.35)); });
  } else if (kind === "giant") {
    // The others are small, and the key word is wider than the stage: the camera runs along it.
    const size = max(3.6, 11 / wide(key)), end = wide(key) * size, x0 = c(4) < 0.5 ? 0 : end * 0.3, before = l.words.slice(0, key).map((_, i) => i);
    let x = x0, y = 0, most = 0;
    for (const i of before) { if (x > x0 && x + wide(i) > x0 + 5.6) { x = x0; y += 1.02; } x += lay(i, 1, x, y, 0, l.words[i].small && c(i + 20) < 0.3 ? other : face).w + GAP; most = max(most, x - x0); }
    for (const i of before) see(i, x0 + most * 0.5 + (spots[i].x + spots[i].w / 2 - x0 - most / 2) * 0.35, spots[i].y / 2 - 0.2, max(4.4, most * 1.5), max(2.6, spots[i].y + 2.4));
    const under = y + 0.55 + size * HIGH;
    lay(key, size, 0, under);
    const mid = under - size * 0.36, cut = min(end * 0.8, end - 1);
    see(key, cut * 0.5 + 0.1 * end * 0.2, mid, cut, size * 1.25, 0, { dur: 0.5 });
    const stay = max(0.5, (l.words[key + 1]?.at ?? l.to) - l.words[key].at - 0.45);
    if (stay > 0.35) see(key, end - cut * 0.5, mid - size * 0.06, cut, size * 1.25, -0.015, { at: l.words[key].at + 0.45, dur: max(0.9, stay * 1.25) });
    let x2 = end;
    const rest = l.words.map((_, i) => i).slice(key + 1), all = rest.reduce((s, i) => s + wide(i) * 1.3 + GAP, 0);
    x2 -= all;
    for (const i of rest) { const s = lay(i, 1.3, x2, under + 1.55); x2 += s.w + GAP; see(i, end - max(all, 5) * 0.55, under + 0.2, max(6, all * 1.4), 4.6); }
  } else if (kind === "alone") {
    // Each word has a place of its own: near, far, leaning.
    let x = 0, y = 0;
    const steps = [1, 2.7, 0.7, 1.9, 1.2, 3];
    l.words.forEach((w, i) => {
      const size = i === key ? max(2.4, 5 / wide(i)) : steps[(i + Math.floor(c(2) * 3)) % 6] * (w.small ? 0.7 : 1), turn = i === key ? 0 : (c(i + 8) - 0.5) * 0.9, f = w.small && c(i + 20) < 0.5 ? other : face, W = wide(i, f) * size;
      if (i) { const p = spots[i - 1], way = c(i + 30) < 0.5 ? 1 : -0.4; x = p.x + p.w * 0.75 + size * 0.5 + 0.5; y = p.y + way * (p.size * 0.6 + size * 1.1) + (way < 0 ? 0 : 0.4); }
      lay(i, size, x, y, turn, f, i !== key && !w.small && c(i + 12) < 0.35);
      const mx = W / 2, my = -size * 0.34;
      see(i, x + mx * cos(turn) - my * sin(turn), y + mx * sin(turn) + my * cos(turn), W * (i === key ? 1.06 : 1.9), size * (i === key ? 1.7 : 2.6), turn * 0.55, { hop: 0.12 });
    });
  } else {
    // One long way, and each word is larger than the one before. It runs on, turns down at a corner, or goes round a wheel.
    let x = 0, y = 0, turn = 0, size = 1;
    const grow = min(1.32, 3.4 ** (1 / max(3, n - 1))), corner = kind === "corner" ? max(1, Math.min(n - 1, Math.round(n * (0.35 + c(3) * 0.3)))) : -1, bend = kind === "wheel" ? (c(4) < 0.7 ? 1 : -1) * (0.2 + c(5) * 0.16) : 0;
    l.words.forEach((w, i) => {
      const before = size;
      if (i) size *= grow * (i === key && i > n / 2 ? 1.5 : 1);
      if (i === corner) { x -= before * GAP * cos(turn); y -= before * GAP * sin(turn); const o = turn; turn += PI / 2; x += -size * HIGH * cos(o) - (before * 0.22) * sin(o); y += -size * HIGH * sin(o) + before * 0.22 * cos(o); }
      else if (i) turn += bend;
      const f = w.small && voice !== 3 && c(i + 20) < 0.25 ? other : face, s = lay(i, size, x, y, turn, f), last = i === key && i > n / 2, my = -size * 0.34;
      const W = last ? s.w * 0.94 : max(s.w * 1.9, size * 4.6), mx = last ? s.w * 0.5 : s.w - W * 0.24;
      see(i, x + mx * cos(turn) - my * sin(turn), y + mx * sin(turn) + my * cos(turn), W, size * (last ? 1.6 : 2.3), turn);
      x += (s.w + size * GAP) * cos(turn); y += (s.w + size * GAP) * sin(turn);
    });
  }
  if (calm) for (const v of views) { v.dur = 1.5; v.a = 0; v.hop = 0; }
  // It never quite stands: once all is there the camera goes on, slowly nearer.
  const v = views.at(-1)!, stays = l.to - v.at - v.dur;
  const nears = stays > 0.4 && Number.isFinite(l.to);
  if (nears) views.push({ ...v, at: v.at + v.dur * 0.7, dur: min(6, stays + 0.8), w: v.w * 0.93, h: v.h * 0.93, x: v.x + (calm ? 0 : v.w * 0.012), a: v.a + (calm ? 0 : 0.02), hop: 0 });
  // Every word that was sung so far stays whole in sight, whatever the shape of the stage. The last slow step may use the room at the edge.
  const tight: Rim = { up: rim.up * 0.93, down: rim.down * 0.93, wide: rim.wide * 0.93 };
  views.forEach((s, i) => {
    s.h = max(s.h, s.w / shape);
    Object.assign(s, hold(s, spots.filter((p, k) => !k || l.name || p.word.at - 0.27 <= s.at).flatMap(cornersOf), shape, nears && i === views.length - 1 ? rim : tight));
    s.w = s.h * shape;
  });
  const box: Scene["box"] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const s of spots) for (const [a, b] of [[0, 0.15], [s.w, 0.15], [0, -0.75], [s.w, -0.75]]) { const p = put({ x: s.x, y: s.y, a: s.turn, s: 1 }, { x: a, y: b * s.size, a: 0, s: 1 }); box[0] = min(box[0], p.x); box[1] = min(box[1], p.y); box[2] = max(box[2], p.x); box[3] = max(box[3], p.y); }
  return { kind, spots, views, box };
}

/** Where the next line lies, seen from this one. `dive`: which word and where its hole is. */
export type Joint = Put & { dive?: { spot: Spot; hole: Hole } };
export function jointOf(a: Scene, b: Scene, seed: string, { hole }: Tools, how: { dive: number; calm?: boolean }): Joint {
  const c = (k: number) => chance(seed, 70 + k), first = b.views[0], last = a.views.at(-1)!;
  if (!how.calm && c(0) < how.dive) {
    // The nearest hole to where the camera is.
    let best: Joint["dive"], near = Infinity;
    for (const spot of a.spots) {
      if (spot.look === "edge" || spot.word.mean === "fall" || spot.word.mean === "spin" || spot.word.mean === "break" || spot.word.mean === "fire") continue;
      const h = hole(spot.text, spot.face);
      if (!h) continue;
      const p = put({ x: spot.x, y: spot.y, a: spot.turn, s: spot.size }, { x: h.x, y: h.y, a: 0, s: 1 }), far = hypot(p.x - last.x, p.y - last.y) / last.h - h.r * spot.size * 2 / last.h - (spot.look === "key" ? 0.4 : 0);
      if (far < near) [near, best] = [far, { spot, hole: h }];
    }
    if (best && near < 0.9) {
      const { spot, hole: h } = best, s = (h.r * spot.size) / (0.5 * hypot(first.w, first.h) * 1.04), at = put({ x: spot.x, y: spot.y, a: spot.turn, s: spot.size }, { x: h.x, y: h.y, a: 0, s: 1 }), turn = last.a + (c(1) - 0.5) * 0.5 - first.a;
      const o = put({ x: 0, y: 0, a: turn, s }, { x: first.x, y: first.y, a: 0, s: 1 });
      return { x: at.x - o.x, y: at.y - o.y, a: turn, s, dive: best };
    }
  }
  // Beside it: on the right, under it, over it, and now and then turned by a quarter.
  const q = c(2), a0 = last.a, turn = how.calm ? 0 : q < 0.14 ? PI / 2 : q < 0.24 ? -PI / 2 : (c(3) - 0.5) * 0.36, s = how.calm ? last.h / first.h : (last.h / first.h) * [0.4, 0.62, 1, 1.5, 2.4][Math.floor(c(4) * 5)];
  // As far as it takes for the two not to touch, from the last thing seen to the first.
  const from = a.spots.at(-1)!, cx = last.x, cy = last.y, a1 = a0 + turn - first.a;
  const o = put({ x: 0, y: 0, a: a1, s }, { x: first.x, y: first.y, a: 0, s: 1 });
  const ways = (how.calm ? [1] : [0, 0.5, 1, 1.5, -0.5, -1]).map((q, k) => {
    const way = q * (PI / 2) + (how.calm ? 0 : (c(6 + k) - 0.5) * 0.4), dx = cos(a0 + way), dy = sin(a0 + way);
    const corners = (x: Scene["box"], p: Put) => [[0, 1], [2, 1], [0, 3], [2, 3]].map(([i, j]) => { const r = put(p, { x: x[i], y: x[j], a: 0, s: 1 }); return r.x * dx + r.y * dy; });
    return { dx, dy, step: max(0, max(...corners(a.box, { x: 0, y: 0, a: 0, s: 1 })) - min(...corners(b.box, { x: cx - o.x, y: cy - o.y, a: a1, s }))) + 0.12 * last.h + from.size * 0.1 };
  }).sort((p, q) => p.step - q.step), { dx, dy, step } = ways[Math.min(ways.length - 1, Math.floor(c(5) * 3))]; // one of the three short ways: a long one shows an empty stage
  return { x: cx - o.x + dx * step, y: cy - o.y + dy * step, a: a1, s };
}

const ease = (u: number) => { u = min(1, max(0, u)); u = u * u * (3 - 2 * u); return 1 - (1 - u) ** 1.7; };
/** From one view to another. A zoom goes straight at the place that stands still in it. */
export function between(p: Cam, q: Cam, u: number, hop = 0): Cam {
  const r = q.h / p.h, h = p.h * r ** u, k = Math.abs(r - 1) < 0.02 ? u : (h - p.h) / (q.h - p.h);
  return { x: p.x + (q.x - p.x) * k, y: p.y + (q.y - p.y) * k, a: p.a + (q.a - p.a) * u, h: h * (1 + hop * 4 * u * (1 - u)) };
}
/** All moves that have begun, one on top of the other: a new one takes over from where the last one is, so nothing ever jerks. */
export function follow(views: (Cam & { at: number; dur: number; hop: number })[], t: number): Cam {
  let c: Cam = views[0];
  for (const v of views) { if (v.at > t) break; c = between(c, v, ease((t - v.at) / v.dur), v.hop); }
  return c;
}
