// What stands still in a clip: houses, shops, trees, hedges, lamps, signs. Made once for each clip, out of its few lines in clips.ts.
import type { Side, Spot } from "./clips";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { box, type View } from "./view.ts";
// @ts-expect-error the same
import { luck } from "./move.ts";

/** `s` is its near end, `end` its far one: the far things are drawn first. */
export type Item = { s: number; end: number; x: number; draw: (v: View) => void };

const BRICK = ["#b5694c", "#c98a62", "#a65a49", "#d9c3a0", "#c57f5f", "#e6dac4", "#b98a72"], ROOF = ["#6d5560", "#5d5a66", "#7b5a50"], DOOR = ["#2f5d74", "#a83a34", "#3f6b4b", "#33343c", "#d9a53a", "#6b4a78"];
const pick = <T,>(a: T[], n: number) => a[Math.floor(luck(n) * a.length)];
const PANE = "#5f7886", PANE_IN = "#7f98a4", LIT = ["#ffd98a", "#ffc766", "#ffe5ad"];

/** A flat piece on the front of a house: the front runs along the road at x. */
const front = (v: View, x: number, a: number, b: number, y0: number, y1: number, col: string, shade: number, raw = false) => v.face([v.pt(x, y0, a), v.pt(x, y0, b), v.pt(x, y1, b), v.pt(x, y1, a)], col, shade, raw);
/** A flat piece that looks at us, across the road. */
const across = (v: View, s: number, x0: number, x1: number, y0: number, y1: number, col: string, shade: number, raw = false) => v.face([v.pt(x0, y0, s), v.pt(x1, y0, s), v.pt(x1, y1, s), v.pt(x0, y1, s)], col, shade, raw);
const lit = (v: View, x: number) => { const sun = -Math.sign(x) * v.sun[0]; return 0.8 + 0.26 * Math.max(0, sun); }; // the front of a house on the side x
const facing = (v: View) => 0.78 + 0.26 * Math.max(0, -v.sun[2]);

function pane(v: View, x: number, a: number, b: number, y0: number, y1: number, shade: number, n: number) {
  const on = v.light.night && luck(n * 3.3) > 0.58;
  front(v, x, a - 0.09, b + 0.09, y0 - 0.1, y1 + 0.09, "#f0ebdf", shade);
  if (on) front(v, x, a, b, y0, y1, pick(LIT, n), 1, true); else { front(v, x, a, b, y0, y1, PANE, shade); front(v, x, a, a + (b - a) * 0.46, y0 + (y1 - y0) * 0.52, y1, PANE_IN, shade); }
}

function house(side: number, x: number, s: number, long: number, n: number, gable: boolean, tall = 5.9): Item {
  const wall = pick(BRICK, n), roof = pick(ROOF, n + 7), door = pick(DOOR, n + 3), X = side * x, back = side * (x + 8.5), mid = side * (x + 4.2), end = s + long, high = tall + 3, bay = luck(n + 11) > 0.4;
  return { s, end, x: X, draw(v) {
    const sh = lit(v, X), z = s - v.s, sg = facing(v);
    if (gable) {
      v.face([v.pt(X, 0, s), v.pt(X, tall, s), v.pt(mid, high, s), v.pt(back, tall, s), v.pt(back, 0, s)], wall, sg);
      if (z < 90) { across(v, s, side * (x + 3.6), side * (x + 4.6), 3.6, 4.8, "#f0ebdf", sg); across(v, s, side * (x + 3.7), side * (x + 4.5), 3.7, 4.7, PANE, sg); }
    }
    front(v, X, s, end, 0, tall, wall, sh);
    v.face([v.pt(side * (x - 0.3), tall - 0.1, s - (gable ? 0.25 : 0)), v.pt(side * (x - 0.3), tall - 0.1, end), v.pt(mid, high, end), v.pt(mid, high, s - (gable ? 0.25 : 0))], roof, sh + 0.05);
    front(v, side * (x - 0.3), s, end, tall - 0.22, tall - 0.04, "#efe9dc", sh);
    const ch = v.loft((l, w, y) => v.pt(mid + w, y, end - 0.7 + l), [box(-0.45, 0.45, 0.4, 0.02, high - 0.7), box(-0.45, 0.45, 0.4, 0.02, high + 0.9)], [wall], "#4a4048"); void ch;
    if (z > 95 || end < v.s) return;
    const u = long / 5.6, W = (k: number) => s + k * u;
    front(v, X, W(4.1), W(5.1), 0.15, 2.3, "#f0ebdf", sh); front(v, X, W(4.2), W(5), 0.15, 2.2, door, sh);
    if (v.light.night && luck(n + 5) > 0.4) front(v, X, W(4.25), W(4.95), 1.95, 2.18, "#ffd98a", 1, true);
    if (bay) {
      const o = side * (x - 0.75), a = W(0.7), b = W(3.2);
      v.face([v.pt(X, 0, a), v.pt(o, 0, a + 0.55), v.pt(o, 2.75, a + 0.55), v.pt(X, 2.75, a)], "#e9dfcb", (sh + sg) / 2);
      front(v, o, a + 0.55, b - 0.55, 0, 2.75, "#e9dfcb", sh + 0.02); pane(v, o, a + 0.7, b - 0.7, 0.95, 2.4, sh + 0.04, n);
      v.face([v.pt(X, 0.95, a + 0.12), v.pt(side * (x - 0.68), 0.95, a + 0.46), v.pt(side * (x - 0.68), 2.4, a + 0.46), v.pt(X, 2.4, a + 0.12)], PANE, 0.9);
      v.face([v.pt(X, 3.2, a), v.pt(X, 3.2, b), v.pt(o, 2.75, b - 0.5), v.pt(o, 2.75, a + 0.5)], roof, sh + 0.08);
    } else pane(v, X, W(0.9), W(2.9), 0.9, 2.3, sh, n);
    pane(v, X, W(0.8), W(2.2), 3.6, 5, sh, n + 21); pane(v, X, W(3.5), W(4.7), 3.6, 5, sh, n + 22);
  } };
}

const AWN = ["#b8433a", "#2f6b6f", "#3d5a80", "#c98a2d", "#5a7a4a", "#7a4668"];
function shop(side: number, x: number, s: number, long: number, n: number, first: boolean): Item {
  const wall = pick(BRICK, n), col = pick(AWN, n + 4), X = side * x, tall = 8.6 + luck(n + 2) * 2, end = s + long, awning = luck(n + 9) > 0.35;
  return { s, end, x: X, draw(v) {
    const sh = lit(v, X), z = s - v.s, night = v.light.night;
    if (first) across(v, s, X, side * (x + 10), 0, tall, wall, facing(v));
    front(v, X, s, end, 0, tall, wall, sh); front(v, X, s, end, tall - 0.35, tall, "#efe6d6", sh + 0.03);
    front(v, X, s + 0.1, end - 0.1, 0, 3, "#2f3138", sh); front(v, X, s + 0.1, end - 0.1, 3, 3.7, col, sh);
    if (night) front(v, X, s + 0.3, end - 1.6, 0.6, 2.8, pick(LIT, n), 1, true);
    else { front(v, X, s + 0.3, end - 1.6, 0.6, 2.8, "#7e97a3", sh); front(v, X, s + 0.5, s + long * 0.4, 0.6, 2.2, "#c9b48f", sh); }
    front(v, X, end - 1.35, end - 0.35, 0.1, 2.6, night ? "#ffcf80" : "#8aa3ad", sh, !!night);
    if (z > 95) return;
    for (let k = 0; k < 4; k++) if (luck(n + k * 1.7) > 0.12) front(v, X, s + 0.6 + k * (long * 0.2), s + 0.6 + k * (long * 0.2) + long * 0.13, 3.22, 3.48, "#f5eddc", sh); // the name over the door, as paper letters
    if (awning) { const o = side * (x - 1.25); const m = 6; for (let k = 0; k < m; k++) { const a = s + 0.2 + ((long - 0.4) * k) / m, b = s + 0.2 + ((long - 0.4) * (k + 1)) / m; v.face([v.pt(X, 3.05, a), v.pt(X, 3.05, b), v.pt(o, 2.5, b), v.pt(o, 2.5, a)], k % 2 ? "#f3ead8" : col, sh + 0.12); } }
    for (const y of [4.6, 7]) if (y + 1.4 < tall) for (let k = 0; k < 3; k++) pane(v, X, s + long * (0.1 + k * 0.3), s + long * (0.28 + k * 0.3), y, y + 1.45, sh, n + k * 5 + y);
  } };
}

function tree(x: number, s: number, n: number, size = 1): Item {
  const g = pick([["#4f7d48", "#6a9a55"], ["#5b8248", "#7fa457"], ["#3f7050", "#5b9062"], ["#7a8a3f", "#9caa52"]], n), h = (4.6 + luck(n) * 2.4) * size;
  return { s: s - 1, end: s + 0.5, x, draw(v) {
    const at = (dx: number, y: number, ds = 0) => v.pt(x + dx, y, s + ds);
    v.stick(at(0, 0), at(0, h * 0.62), 0.32 * size, "#6b4b37", 0.9);
    const blobs = [[0, 0.98, 1.5], [-1.15, 0.74, 1.15], [1.15, 0.76, 1.2], [0.1, 0.66, 1.35]];
    for (const [dx, y, r] of blobs) v.ball(at(dx * size, h * y), r * size, g[0], 0.92);
    for (const [dx, y, r] of blobs) v.ball(at((dx + (v.sun[0] < 0 ? -0.3 : 0.3)) * size, h * y + 0.32 * size), r * 0.66 * size, g[1], 1);
  } };
}

function hedge(side: number, x: number, s: number, long: number, n: number, high: number): Item {
  const X = side * x, col = pick(["#4d7440", "#557c44", "#466c40"], n);
  return { s, end: s + long, x: X, draw(v) {
    const sh = lit(v, X);
    front(v, X, s, s + long, 0, high, col, sh * 0.98);
    v.face([v.pt(X, high, s), v.pt(X, high, s + long), v.pt(side * (x + 1.3), high, s + long), v.pt(side * (x + 1.3), high, s)], "#6f9a50", 1.02);
    if (s - v.s > 80) return;
    for (let k = 0; k < 4; k++) { const at = s + (k + luck(n + k)) * (long / 4), r = 0.35 + luck(n * 2 + k) * 0.35; v.ball(v.pt(side * (x + 0.45), high - 0.05, at), r, k % 2 ? "#6f9a50" : col, 1); }
    for (let k = 0; k < 3; k++) { const at = s + (k + luck(n + k + 9)) * (long / 3); front(v, side * (x - 0.02), at, at + 0.9, high * 0.25, high * 0.6, "#3f6238", sh); }
  } };
}

/** A row along one side of the road, as many as fit. `holes` are the side roads. */
export function row(r: Side, holes: [number, number][], seed: number): Item[] {
  const [side, what, from, to, x] = r, out: Item[] = [];
  const free = (a: number, b: number) => !holes.some(([p, q]) => b > p && a < q);
  let first = true;
  const step = (long: number, gap: number, make: (s: number, n: number, first: boolean) => Item[]) => {
    for (let s = from, n = seed; s + long <= to + 0.01; n++) {
      const hole = holes.find(([p, q]) => s + long > p && s < q);
      if (hole) { s = hole[1]; first = true; continue; }
      out.push(...make(s, n, first)); first = false; s += long + gap;
    }
  };
  if (what === "terrace") step(5.6, 0, (s, n, f) => [{ ...low(side, x - 1.9, s, 5.6), }, house(side, x, s, 5.6, n, f)]);
  if (what === "semi") step(13, 4, (s, n) => [house(side, x, s, 6.5, n, true, 5.4), house(side, x, s + 6.5, 6.5, n + 40, false, 5.4), ...(luck(n) > 0.3 ? [tree(side * (x - 2.2), s - 1.9, n, 0.6)] : []), hedge(side, x - 4.4, s + 1, 9, n, 1.05)]);
  if (what === "shops") step(7, 0, (s, n, f) => [shop(side, x, s, 7, n, f)]);
  if (what === "hedge") step(6, 0, (s, n) => [hedge(side, x, s, 6, n, 1.75)]);
  if (what === "trees") step(9, 0, (s, n) => (free(s, s + 9) ? [tree(side * (x + luck(n + 3) * 5), s + luck(n) * 5, n, 0.9 + luck(n + 8) * 0.5)] : []));
  if (what === "wood") step(5, 0, (s, n) => [tree(side * (x + luck(n + 3) * 9), s + luck(n) * 3, n, 1 + luck(n + 8) * 0.6), tree(side * (x + 9 + luck(n + 5) * 9), s + 2, n + 50, 1.3)]);
  if (what === "wall") step(5, 0, (s) => [low(side, x, s, 5, 1.1, "#a8998a")]);
  if (what === "rail") step(8, 0, (s) => [{ s, end: s + 8, x: side * x, draw: (v) => { for (const a of [s + 0.1, s + 4]) v.stick(v.pt(side * x, 0, a), v.pt(side * x, 0.72, a), 0.1, "#8d949b"); front(v, side * (x - 0.05), s, s + 8, 0.48, 0.78, "#c3c9ce", lit(v, side * x)); front(v, side * (x - 0.06), s, s + 8, 0.6, 0.64, "#8d949b", 1); } }]);
  if (what === "lamps") step(2, 28, (s) => [lamp(side, x, s)]);
  return out;
}

const low = (side: number, x: number, s: number, long: number, high = 0.8, col = "#9b5f4a"): Item => ({ s, end: s + long, x: side * x, draw(v) {
  front(v, side * x, s, s + long - 1.2, 0, high, col, lit(v, side * x)); v.face([v.pt(side * x, high, s), v.pt(side * x, high, s + long - 1.2), v.pt(side * (x + 0.3), high, s + long - 1.2), v.pt(side * (x + 0.3), high, s)], "#d8cdbb", 1.02);
  across(v, s, side * x, side * (x + 0.3), 0, high, col, facing(v));
} });

const lamp = (side: number, x: number, s: number): Item => ({ s, end: s + 0.2, x: side * x, draw(v) {
  const X = side * x, P = "#5d656d"; v.stick(v.pt(X, 0, s), v.pt(X, 1, s), 0.2, P); v.stick(v.pt(X, 1, s), v.pt(X, 6.6, s), 0.12, P); v.stick(v.pt(X, 6.6, s), v.pt(X - side * 1.5, 6.95, s), 0.1, P);
  const p = v.pt(X - side * 1.6, 6.9, s); v.stick(v.pt(X - side * 1.3, 6.93, s), v.pt(X - side * 1.9, 6.93, s), 0.17, v.light.night ? "#ffe2a6" : "#8a9198", 1, !!v.light.night);
  if (v.light.night) v.glow(p, 3.4, "#ffc56b", 0.85);
} });

/** A sign on a post, looking at us. */
function board(v: View, x: number, y: number, s: number, draw: (c: CanvasRenderingContext2D) => void) {
  const p = v.pt(x, y, s); if (p[2] < 1 || p[2] > 130) return;
  const [px, py] = v.out(p), k = v.f / p[2], c = v.ctx;
  c.save(); c.translate(px, py); c.scale(k, k); draw(c); c.restore();
}
const post = (v: View, x: number, s: number, y: number) => v.stick(v.pt(x, 0, s), v.pt(x, y, s), 0.08, "#8a9198");

/** One thing that stands by itself. */
export function one([what, x, s, more]: Spot, n: number, at?: (v: View) => string): Item {
  const item = (draw: (v: View) => void, long = 0.3): Item => ({ s, end: s + long, x, draw });
  const col = (v: View, c: string) => v.tone(c, 1, v.pt(x, 1.5, s));
  switch (what) {
    case "tree": return tree(x, s, n, (more as number) ?? 1);
    case "thirty": return item((v) => { post(v, x, s, 2.7); board(v, x, 2.6, s, (c) => { for (const [r, f] of [[0.38, "#c8202a"], [0.29, "#f6f4ee"]] as const) { c.beginPath(); c.arc(0, 0, r, 0, 7); c.fillStyle = col(v, f); c.fill(); } c.fillStyle = col(v, "#1d1d20"); c.font = "700 0.34px Arial"; c.textAlign = "center"; c.textBaseline = "middle"; c.fillText(String(more ?? 30), 0, 0.02); }); });
    case "warn": return item((v) => { post(v, x, s, 2.5); board(v, x, 2.5, s, (c) => {
      for (const [r, f] of [[0.55, "#c8202a"], [0.38, "#f6f4ee"]] as const) { c.beginPath(); for (let i = 0; i < 3; i++) { const a = -Math.PI / 2 + (i * Math.PI * 2) / 3; c.lineTo(Math.cos(a) * r, Math.sin(a) * r); } c.closePath(); c.lineJoin = "round"; c.lineWidth = 0.08; c.strokeStyle = c.fillStyle = col(v, f); c.fill(); if (r > 0.5) c.stroke(); }
      c.strokeStyle = c.fillStyle = col(v, "#1d1d20"); c.lineWidth = 0.07; c.lineCap = "round"; c.beginPath();
      if (more === "bend") { c.moveTo(-0.05, 0.14); c.lineTo(-0.05, 0); c.quadraticCurveTo(-0.05, -0.1, 0.09, -0.12); c.stroke(); }
      else { c.moveTo(0, -0.18); c.lineTo(0, 0.14); c.moveTo(-0.11, 0.02); c.lineTo(0.11, 0.02); c.stroke(); }
    }); });
    case "beacon": return item((v) => { // the post of a zebra crossing
      for (let k = 0; k < 6; k++) v.stick(v.pt(x, k * 0.42 + 0.1, s), v.pt(x, k * 0.42 + 0.32, s), 0.13, k % 2 ? "#f4f2ea" : "#26262a");
      const on = (v.t + (x > 0 ? 0.6 : 0)) % 1.4 < 0.8; v.ball(v.pt(x, 2.78, s), 0.2, on ? "#ffb021" : "#e08a1a", 1, on); if (on) v.glow(v.pt(x, 2.78, s), 0.7, "#ffa21a", 0.4); });
    case "lights": return item((v) => {
      const now = at?.(v) ?? "green", P = "#33363c"; v.stick(v.pt(x, 0, s), v.pt(x, 2.2, s), 0.12, P);
      v.loft((l, w, y) => v.pt(x + w, y, s + l), [box(-0.14, 0.14, 0.2, 0.03, 2.1), box(-0.14, 0.14, 0.2, 0.03, 3.15)], ["#1f2125"], "#1f2125");
      for (const [y, c, dim] of [[2.95, "red", "#4a2224"], [2.63, "amber", "#4a3a20"], [2.31, "green", "#1f4030"]] as const) { const on = now === c, p = v.pt(x, y, s - 0.17), full = { red: "#ff3a30", amber: "#ffb021", green: "#35e08a" }[c]; v.ball(p, 0.12, on ? full : dim, 1, on); if (on) v.glow(p, v.light.night ? 1.5 : 0.7, full, 0.75); }
    });
    case "stop": return item((v) => { // a bus stop with its shelter
      const G = "#aac3cb"; for (const a of [0, 3.6]) v.stick(v.pt(x, 0, s + a), v.pt(x, 2.3, s + a), 0.09, "#4a4f57");
      v.ctx.globalAlpha = 0.6; front(v, x, s, s + 3.6, 0.3, 2.2, G, 1); v.ctx.globalAlpha = 1;
      v.face([v.pt(x - 0.2, 2.35, s - 0.1), v.pt(x - 0.2, 2.35, s + 3.7), v.pt(x + 1.3, 2.35, s + 3.7), v.pt(x + 1.3, 2.35, s - 0.1)], "#4a4f57", 0.8); across(v, s - 0.1, x - 0.2, x + 1.3, 2.3, 2.5, "#c92f2f", 1);
      v.stick(v.pt(x + 1.3, 0, s - 1), v.pt(x + 1.3, 2.8, s - 1), 0.08, "#4a4f57"); board(v, x + 1.3, 2.75, s - 1, (c) => { c.beginPath(); c.arc(0, 0, 0.3, 0, 7); c.fillStyle = col(v, "#c92f2f"); c.fill(); c.fillStyle = col(v, "#f6f4ee"); c.fillRect(-0.34, -0.07, 0.68, 0.14); });
    }, 4);
    case "postbox": return item((v) => { v.loft((l, w, y) => v.pt(x + w, y, s + l), [box(-0.24, 0.24, 0.24, 0.1, 0), box(-0.24, 0.24, 0.24, 0.1, 1.35), box(-0.2, 0.2, 0.2, 0.09, 1.55)], ["#c4262e"], "#a81f27"); across(v, s - 0.25, x - 0.13, x + 0.13, 1.12, 1.18, "#26262a", 1); across(v, s - 0.25, x - 0.1, x + 0.1, 0.75, 0.98, "#f1ece0", 1); });
    case "phone": return item((v) => { const b = v.loft((l, w, y) => v.pt(x + w, y, s + l), [box(-0.45, 0.45, 0.45, 0.04, 0), box(-0.45, 0.45, 0.45, 0.04, 2.3), box(-0.36, 0.36, 0.36, 0.04, 2.5)], ["#c4262e"], "#a81f27"); for (const i of [0, 2, 6]) for (let r = 0; r < 5; r++) for (let k = 0; k < 3; k++) b.put(0, i, 0.14 + k * 0.25, 0.35 + k * 0.25, 0.14 + r * 0.14, 0.26 + r * 0.14, "#a9c0c8"); });
    case "bin": return item((v) => { v.loft((l, w, y) => v.pt(x + w, y, s + l), [box(-0.28, 0.28, 0.26, 0.05, 0.08), box(-0.34, 0.34, 0.3, 0.05, 1)], [(more as string) ?? "#3f6b4b"], "#2f3138"); });
    case "gate": return item((v) => { for (let k = 0; k < 4; k++) front(v, x + 0.02 * k, s, s + 4, 0.25 + k * 0.28, 0.36 + k * 0.28, "#c9b99a", 0.95); for (const a of [s, s + 4]) v.stick(v.pt(x, 0, a), v.pt(x, 1.4, a), 0.16, "#7a6450"); }, 4);
    case "bridge": return item((v) => { // a footbridge over both roads
      for (const X of [-10.5, 13]) v.loft((l, w, y) => v.pt(X + w, y, s + l), [box(-0.8, 0.8, 0.6, 0.05, 0), box(-0.8, 0.8, 0.6, 0.05, 6.2)], ["#b9b4a8"]);
      v.face([v.pt(-16, 6, s), v.pt(18, 6, s), v.pt(18, 6, s + 3), v.pt(-16, 6, s + 3)], "#8a867c", 0.7); across(v, s, -16, 18, 6, 7, "#cfcabd", facing(v)); for (let k = 0; k < 23; k++) v.stick(v.pt(-15.5 + k * 1.5, 7, s), v.pt(-15.5 + k * 1.5, 8.1, s), 0.05, "#5f7886"); across(v, s, -16, 18, 8.05, 8.15, "#5f7886", 1);
    }, 3);
    case "way": return item((v) => { // the large green sign of a main road
      for (const w of [-1.4, 1.4]) v.stick(v.pt(x + w, 0, s), v.pt(x + w, 4, s), 0.14, "#8a9198"); across(v, s, x - 2, x + 2, 1.9, 4.5, "#f4f2ea", 0.96); across(v, s, x - 1.92, x + 1.92, 1.98, 4.42, "#1f6b4c", 0.98);
      across(v, s - 0.02, x - 0.06, x + 0.12, 2.2, 4.1, "#f4f2ea", 1); v.face([v.pt(x - 0.06, 2.7, s - 0.02), v.pt(x - 0.06, 2.95, s - 0.02), v.pt(x - 0.8, 3.5, s - 0.02), v.pt(x - 0.9, 3.32, s - 0.02)], "#f4f2ea", 1);
      for (const [a, b, y] of [[-1.6, -0.6, 3.75], [0.5, 1.6, 3.6], [0.5, 1.3, 3.15]]) across(v, s - 0.02, x + a, x + b, y, y + 0.2, "#f2c531", 1); });
    case "cones": return item((v) => { for (let k = 0; k < 4; k++) { const q = (r: number, y: number) => box(-r, r, r, r * 0.3, y); v.loft((l, w, y) => v.pt(x + w, y, s + l + k * 1.6), [q(0.2, 0), q(0.13, 0.35), q(0.09, 0.5), q(0.04, 0.72)], ["#f0632a", "#f4f2ea", "#f0632a"], "#f0632a"); } }, 6);
  }
}
