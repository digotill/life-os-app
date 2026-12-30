// Draws a clip at one moment: `scene(ctx, clip, t, w, h)` gives the same picture each time. Nothing here keeps a state besides what never
// changes in a clip, such as its houses. Layers: sky, far hills, ground, road, shadows, all that stands or moves from far to near, rain, our car.
import type { Actor, Clip, Hazard } from "./clips";
import type { Ctx, Light, P3 } from "./view";
import type { Place } from "./move";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { look, own, shows, where } from "./clips.ts";
// @ts-expect-error the same
import { MOVERS, SIZE } from "./shapes.ts";
// @ts-expect-error the same
import { box, EYE, View } from "./view.ts";
// @ts-expect-error the same
import { clamp, luck } from "./move.ts";
// @ts-expect-error the same
import { one, row, type Item } from "./places.ts";

const LIGHTS: Record<Clip["light"], Light> = {
  day: { sky: ["#8fc1dc", "#dcecef"], haze: "#d3e2e4", far: 175, sun: [-0.55, 0.7, -0.5], tint: [1, 1, 0.98], hills: ["#a9c4c0", "#8fb39a"], shadow: 0.2 },
  bright: { sky: ["#6fb4dc", "#d3ebf2"], haze: "#cfe3e8", far: 210, sun: [0.6, 0.65, -0.45], tint: [1.04, 1.03, 0.98], hills: ["#a3c6c8", "#86b48c"], shadow: 0.24 },
  grey: { sky: ["#aebbc2", "#dfe3e2"], haze: "#d3d9d9", far: 130, sun: [-0.2, 0.9, -0.3], tint: [0.94, 0.96, 0.98], hills: ["#b9c4c4", "#a1b1a8"], shadow: 0.13 },
  rain: { sky: ["#7f8d97", "#b9c3c6"], haze: "#aeb9bd", far: 105, sun: [0, 1, -0.2], tint: [0.8, 0.85, 0.9], hills: ["#a2aeb3", "#8f9f9f"], rain: true, wet: true, shadow: 0.16 },
  gold: { sky: ["#8fb0c9", "#ffd9a0"], haze: "#f7d8ae", far: 165, sun: [0.75, 0.4, -0.35], tint: [1.06, 0.97, 0.84], hills: ["#d9b59a", "#b0a075"], shadow: 0.24 },
  night: { sky: ["#0f1830", "#2f3a5c"], haze: "#1a2238", far: 200, sun: [0.3, 0.8, -0.4], tint: [0.3, 0.34, 0.5], hills: ["#1b2440", "#141b30"], night: true, shadow: 0.25 },
};

// ---- What stands still, once for each clip ----
const built = new WeakMap<Clip, Item[]>();
function items(c: Clip): Item[] {
  let all = built.get(c);
  if (!all) {
    const holes = (side: number) => c.gaps.filter((g) => !g[0] || g[0] === side).map(([, s, w]): [number, number] => [s - w - 2.4, s + w + 2.4]);
    const signal = (v: View) => { let now = c.signal?.[0][1] ?? "green"; for (const [t, state] of c.signal ?? []) if (v.t >= t) now = state; return now; };
    all = [...c.sides.flatMap((r, i) => row(r, r[1] === "lamps" ? [] : holes(r[0]), 100 * i + c.length)), ...c.spots.map((p, i) => one(p, i * 7 + c.length, signal))].sort((a, b) => b.end - a.end);
    built.set(c, all);
  }
  return all;
}

// ---- The ground ----
function sky(v: View, c: Clip) {
  const { ctx, w, h, light } = v, line = v.cy - v.f * v.nod;
  const g = ctx.createLinearGradient(0, 0, 0, line);
  g.addColorStop(0, light.sky[0]); g.addColorStop(1, light.sky[1]);
  ctx.fillStyle = g; ctx.fillRect(0, 0, w, h);
  const turn = v.own[1], at = (a: number) => w / 2 + (a - turn) * v.f; // what is far away goes past only when the road turns
  if (light.night) { ctx.fillStyle = "#e8ecff"; for (let i = 0; i < 60; i++) { ctx.globalAlpha = 0.25 + luck(i) * 0.5; ctx.beginPath(); ctx.arc(at((luck(i * 3) - 0.5) * 1.6), luck(i * 5 + 1) * line * 0.8, w * 0.0006 * (1 + luck(i + 9)), 0, 7); ctx.fill(); } ctx.globalAlpha = 1; ctx.beginPath(); ctx.arc(at(0.3), h * 0.1, w * 0.017, 0, 7); ctx.fillStyle = "#f4efdc"; ctx.fill(); }
  else if (!light.rain) {
    if (light.sky[1] === "#ffd9a0") { const X = at(0.34), Y = line - h * 0.1; const s = ctx.createRadialGradient(X, Y, 0, X, Y, w * 0.4); s.addColorStop(0, "rgba(255,238,190,.95)"); s.addColorStop(0.1, "rgba(255,226,160,.6)"); s.addColorStop(1, "rgba(255,217,160,0)"); ctx.fillStyle = s; ctx.fillRect(0, 0, w, line); }
    ctx.fillStyle = light.far < 150 ? "#c9d1d3" : light.sky[1] === "#ffd9a0" ? "#fbe3c4" : "#f3f8f8";
    for (let i = 0; i < 7; i++) { const X = at((luck(i * 11 + c.length) - 0.5) * 1.7) + v.t * w * 0.0006, Y = line * (0.16 + luck(i * 5 + 2) * 0.5), r = w * (0.016 + luck(i + 3) * 0.016); ctx.beginPath(); for (const [dx, dy, q] of [[-1.7, 0.2, 0.7], [-0.7, -0.25, 1], [0.6, -0.1, 0.85], [1.6, 0.25, 0.6]]) { ctx.moveTo(X + dx * r + q * r, Y + dy * r); ctx.arc(X + dx * r, Y + dy * r, q * r, 0, 7); } ctx.rect(X - 1.7 * r, Y + 0.1 * r, 3.3 * r, 0.75 * r); ctx.fill(); }
  }
  for (const [n, high] of [[0, 0.075], [1, 0.045]]) {
    ctx.fillStyle = light.hills[n]; ctx.beginPath(); ctx.moveTo(0, line + 2);
    for (let i = 0; i <= 40; i++) { const a = (i / 40 - 0.5) * (w / v.f) + turn, q = Math.sin(a * 5 + n * 2 + c.length) * 0.5 + Math.sin(a * 11 + n) * 0.28; ctx.lineTo((i / 40) * w, line - h * high * (0.75 + q * 0.55)); }
    ctx.lineTo(w, line + 2); ctx.fill();
  }
}

const EARTH = { town: "#b7b1a2", green: "#86a85a" }, PAVE = "#c9c3b6", KERB = "#e2dccf", TAR = "#64676d", WET = "#565c64", PAINT = "#f1eee4";

function ground(v: View, c: Clip) {
  const { road } = c, [L, R] = road.edge, s = v.s, far = s + 240, near = s - 2, tar = v.light.wet ? WET : TAR;
  const line = v.cy - v.f * v.nod;
  // the land, down to the bottom of the picture
  const g = v.ctx.createLinearGradient(0, line, 0, v.h), land = road.garden ?? EARTH[road.ground];
  for (const z of [240, 100, 50, 25, 12, 6, 3.5]) g.addColorStop(clamp((v.f * EYE) / z / (v.h - line), 0, 1), v.tone(land, 0.97, [v.light.night ? 5 : 0, 0, z]));
  v.ctx.fillStyle = g; v.ctx.fillRect(0, line - 0.5, v.w, v.h - line + 1);
  const open = (side: number) => c.gaps.filter((q) => !q[0] || q[0] === side);
  /** The pieces of a long strip between the side roads. */
  const pieces = (side: number, w: number, draw: (a: number, b: number) => void) => { let a = near; for (const [, at, half] of [...open(side)].sort((x, y) => x[1] - y[1])) { if (at + half + w < a) continue; draw(a, at - half - w); a = at + half + w; } draw(a, far); };
  if (road.ground === "green" && !road.pave) for (const [a, b] of [[L - 1.6, L], [R, R + 1.6]]) v.strip(a, b, near, far, "#93b566");
  if (road.pave) for (const side of [-1, 1]) {
    const e = side < 0 ? L : R, o = e + side * road.pave;
    pieces(side, 0, (a, b) => { v.strip(Math.min(e, o), Math.max(e, o), a, b, PAVE); });
    for (let k = Math.ceil((s + 1) / 3); k * 3 < s + 45; k++) if (!open(side).some(([, at, half]) => Math.abs(k * 3 - at) < half + 0.5)) v.strip(Math.min(e, o), Math.max(e, o), k * 3, k * 3 + 0.05, "#aaa497"); // the slabs
  }
  for (const side of [-1, 1]) for (const [, at, half] of open(side)) {
    const e = side < 0 ? L : R, o = side * 75, x1 = Math.min(e, o), x2 = Math.max(e, o), end = Math.max(at + half + road.pave, at + half);
    if (end < s || at - half - 3 > far) continue;
    if (road.pave) { v.strip(x1, x2, at - half - road.pave, at - half, PAVE); v.strip(x1, x2, at + half, at + half + road.pave, PAVE); v.strip(x1, x2, at - half - 0.12, at - half, KERB); v.strip(x1, x2, at + half, at + half + 0.12, KERB); }
    v.strip(side < 0 ? x1 : e - 0.4, side < 0 ? e + 0.4 : x2, at - half, at + half, tar);
    for (const n of [-1, 1]) v.face([v.pt(e - side * 0.4, 0, at + n * (half + 2.7)), v.pt(e, 0, at + n * (half + 2.4)), v.pt(e + side * 0.7, 0, at + n * (half + 0.7)), v.pt(e + side * 2.4, 0, at + n * (half - 0.2)), v.pt(e - side * 0.4, 0, at + n * (half - 0.2))], tar);
    // give way: a double broken line at the mouth
    if (!c.signal) for (const d of [0.25, 0.6]) for (let k = 0; k < 6; k++) { const z = at - half + (k + 0.2) * (half / 3); v.strip(Math.min(e + side * d, e + side * (d + 0.18)), Math.max(e + side * d, e + side * (d + 0.18)), z, z + half / 5, PAINT); }
    for (let k = 1; k < 8; k++) v.strip(Math.min(e + side * k * 5, e + side * (k * 5 + 2.6)), Math.max(e + side * k * 5, e + side * (k * 5 + 2.6)), at - 0.06, at + 0.06, PAINT);
  }
  v.strip(L, R, near, far, tar);
  if (road.other) { v.strip(road.other[0], road.other[1], near, far, tar); v.strip(R, road.other[0], near, far, "#93b566"); }
  if (road.pave) for (const side of [-1, 1]) { const e = side < 0 ? L : R; pieces(side, 2.4, (a, b) => { v.strip(Math.min(e, e + side * 0.14), Math.max(e, e + side * 0.14), a, b, KERB); v.strip(Math.min(e, e - side * 0.35), Math.max(e, e - side * 0.35), a, b, "rgba(30,32,38,.18)", 1, true); }); }
  // a lighter patch here and there, so that one sees the road go by
  for (let k = Math.floor(s / 9); k < s / 9 + 9; k++) { const n = luck(k * 3.7), x = L + 0.6 + n * (R - L - 2.6), z = k * 9 + luck(k) * 5; if (n > 0.25) v.strip(x, x + 0.8 + luck(k + 5) * 1.3, z, z + 1.2 + luck(k + 2) * 3, v.light.wet ? "#7d8a94" : n > 0.6 ? "#6e7177" : "#5d6066"); }
  const holes = c.zebras.map((z): [number, number] => [z - 9, z + 9]);
  const cross = c.gaps.filter((q) => !q[0]).map(([, at, half]): [number, number] => [at - half - 3, at + half + 3]);
  for (const [x, long, room] of road.lines) {
    if (!room) { v.strip(x - 0.07, x + 0.07, near, far, PAINT); continue; }
    const step = long + room; for (let k = Math.floor(s / step); k * step < s + 150; k++) { const a = k * step; if (![...holes, ...cross].some(([p, q]) => a + long > p && a < q)) v.strip(x - 0.065, x + 0.065, a, a + long, PAINT); }
  }
  for (const [, at, half] of c.gaps.filter((q) => !q[0])) { const p = at - half - 2.6; v.strip(L + 0.2, -0.1, p, p + 0.32, PAINT); v.strip(0.1, R - 0.2, at + half + 2.3, at + half + 2.62, PAINT); }
  for (const z of c.zebras) {
    if (z < s - 4 || z > far) continue;
    v.strip(L, R, z - 1.6, z + 1.6, "#54575d");
    for (let x = L + 0.35; x < R - 0.3; x += 1.2) v.strip(x, x + 0.6, z - 1.5, z + 1.5, "#faf8f0");
    for (const x of [L + 0.1, R - 0.7]) for (const n of [-1, 1]) for (let k = 0; k < 6; k++) { const a = z + n * (2.6 + k), b = z + n * (3.6 + k), l = k % 2 ? x : x + 0.6, r = k % 2 ? x + 0.6 : x; v.face([v.pt(l, 0, a), v.pt(l + 0.12, 0, a), v.pt(r + 0.12, 0, b), v.pt(r, 0, b)], PAINT); } // the zigzag
    v.strip(L + 0.2, -0.1, z - 2.3, z - 2.1, PAINT);
  }
}

function shadow(v: View, a: Actor, p: Place) {
  const k = SIZE[a.kind], small = a.kind === "person" || a.kind === "cyclist" || a.kind === "ball", fr = v.frame(p.x, p.s, p.yaw), push = Math.min(1.1, k[2] * 0.28), night = v.light.night;
  const dx = night ? 0 : -v.sun[0] * push, c = v.ctx, dark = `rgba(20,24,40,${v.light.shadow})`;
  if (small) {
    const o = fr(0, 0, 0); if (o[2] < 1) return;
    const [x, y] = v.out(o), f = v.f / o[2], wide = a.kind === "cyclist" ? 0.45 : 0.36;
    c.fillStyle = dark; c.beginPath(); c.ellipse(x + dx * f * 0.4, y, wide * f, Math.max(0.5, (0.36 * f * EYE) / o[2]), 0, 0, 7); c.fill(); return;
  }
  const r = box(-k[0] - 0.1, k[0] + 0.1, k[1] + 0.08, 0.3, 0);
  v.face(r.map(([l, w]: number[]) => { const q = fr(l, w, 0); return [q[0] + dx * 0.5, q[1], q[2]] as P3; }), dark, 1, true);
  v.face(r.map(([l, w]: number[]) => fr(l * 0.96, w * 0.92, 0)), "rgba(16,18,28,.42)", 1, true);
}

/** Lamps on the wet or the dark road, as soft long patches. */
function shine(v: View, p: P3, col: string, a: number, wide = 0.5) {
  if (p[2] < 2) return;
  const [x, y] = v.out([p[0], -EYE + p[2] * v.nod, p[2]]), f = v.f / p[2], c = v.ctx, high = Math.min(v.h * 0.35, f * 1.5);
  const g = c.createLinearGradient(0, y, 0, y + high), n = parseInt(col.slice(1), 16), q = `${n >> 16},${(n >> 8) & 255},${n & 255}`;
  g.addColorStop(0, `rgba(${q},${a})`); g.addColorStop(1, `rgba(${q},0)`);
  c.save(); c.globalCompositeOperation = "lighter"; c.fillStyle = g; c.fillRect(x - (wide * f) / 2, y, wide * f, high); c.restore();
}

function pools(v: View, c: Clip) {
  for (const r of c.sides) if (r[1] === "lamps") for (let s = r[2]; s < r[3]; s += 30) {
    const z = s - v.s; if (z < 2 || z > 130) continue;
    const p = v.pt(r[0] * (r[4] - 1.8), 0, s), [x, y] = v.out(p), f = v.f / p[2], k = v.ctx;
    k.save(); k.globalCompositeOperation = "lighter"; k.translate(x, y); k.scale(1, clamp(EYE / p[2], 0.015, 0.4) * 1.15);
    const g = k.createRadialGradient(0, 0, 0, 0, 0, 5.5 * f); g.addColorStop(0, "rgba(255,190,105,.34)"); g.addColorStop(0.5, "rgba(255,180,95,.13)"); g.addColorStop(1, "rgba(255,180,95,0)");
    k.fillStyle = g; k.beginPath(); k.arc(0, 0, 5.5 * f, 0, 7); k.fill(); k.restore();
  }
}

/** What a car ahead throws on the road at night: its beam. */
function beam(v: View, fr: (l: number, w: number, y: number) => P3, front: number) {
  for (const [far, a] of [[16, 0.07], [9, 0.1], [5, 0.12]]) v.face([fr(front, -0.7, 0), fr(front, 0.7, 0), fr(front + far, far * 0.26 + 0.6, 0), fr(front + far, -far * 0.26 - 0.6, 0)], `rgba(255,238,190,${a})`, 1, true);
}

function rain(v: View) {
  const { ctx: c, w, h, t } = v;
  c.strokeStyle = "rgba(225,235,242,.34)"; c.lineCap = "round";
  for (let i = 0; i < 110; i++) {
    const deep = 0.4 + luck(i) * 0.9, fall = (t * (1.5 + deep) + luck(i * 7)) % 1, n = Math.floor(t * (1.5 + deep) + luck(i * 7)), x = luck(i * 13 + n * 3.1) * w * 1.1 - w * 0.05, y = fall * h * 1.1 - h * 0.1;
    c.lineWidth = Math.max(0.5, w * 0.0011 * deep); c.beginPath(); c.moveTo(x, y); c.lineTo(x + (x / w - 0.5) * h * 0.03, y + h * 0.05 * deep); c.stroke();
  }
  // drops on the glass: each sits until the wiper takes it
  const wipe = (t % 1.7) / 1.7;
  for (let i = 0; i < 46; i++) {
    const n = Math.floor(t / 1.7 + 0), x = luck(i * 3.3 + n * 17), y = luck(i * 9.1 + n * 5) * 0.8, born = 0.25 + luck(i * 5 + n) * 0.7;
    if (wipe < born) continue;
    c.fillStyle = "rgba(235,242,246,.38)"; c.beginPath(); c.arc(x * w, y * h, w * (0.0016 + luck(i) * 0.0022), 0, 7); c.fill();
  }
}

function wipers(v: View) {
  const { ctx: c, w, h, t } = v, k = (t % 1.7) / 1.7, sweep = k < 0.55 ? Math.sin((k / 0.55) * Math.PI) : 0;
  c.strokeStyle = "#1b1d22"; c.lineCap = "round";
  for (const x of [0.2, 0.62]) {
    const a = -0.06 - sweep * 1.75, X = x * w, Y = h * 0.965, len = w * 0.34, tx = X + Math.cos(a) * len, ty = Y + Math.sin(a) * len;
    c.lineWidth = w * 0.004; c.beginPath(); c.moveTo(X, Y); c.lineTo(tx, ty); c.stroke();
    c.lineWidth = w * 0.0065; c.beginPath(); c.moveTo(X + (tx - X) * 0.35, Y + (ty - Y) * 0.35); c.lineTo(tx, ty); c.stroke();
  }
}

/** Our own car: a bit of its bonnet, the edge of the glass, the mirror. */
function cab(v: View, c: Clip) {
  const { ctx: k, w, h } = v, dip = -v.nod * h * 0.5, y = h * 0.93 + dip, near: P3 = [0, 0, 4], dark = v.light.night;
  const paint = dark ? v.tone(c.paint, 0.6, [40, 0, 4]) : v.tone(c.paint, 0.96, near), top = dark ? v.tone(c.paint, 0.9, [40, 0, 4]) : v.tone(c.paint, 1.1, near);
  k.fillStyle = paint; k.beginPath(); k.moveTo(-5, h + 5); k.lineTo(-5, y + h * 0.035); k.bezierCurveTo(w * 0.12, y - h * 0.004, w * 0.28, y - h * 0.012, w * 0.5, y - h * 0.012); k.bezierCurveTo(w * 0.72, y - h * 0.012, w * 0.88, y - h * 0.004, w + 5, y + h * 0.035); k.lineTo(w + 5, h + 5); k.fill();
  k.fillStyle = top; k.beginPath(); k.moveTo(w * 0.3, h + 5); k.quadraticCurveTo(w * 0.33, y, w * 0.4, y - h * 0.0118); k.lineTo(w * 0.6, y - h * 0.0118); k.quadraticCurveTo(w * 0.67, y, w * 0.7, h + 5); k.fill();
  if (v.light.rain) wipers(v);
  const D = "#1d1f24";
  k.fillStyle = D; k.beginPath(); k.moveTo(-1, h + 1); k.lineTo(-1, h * 0.985); k.quadraticCurveTo(w * 0.5, h * 0.968, w + 1, h * 0.985); k.lineTo(w + 1, h + 1); k.fill();
  for (const n of [0, 1]) { const X = (q: number) => (n ? w - q * w : q * w); k.beginPath(); k.moveTo(X(-0.01), -1); k.lineTo(X(0.05), -1); k.quadraticCurveTo(X(0.012), h * 0.16, X(0.004), h * 0.6); k.lineTo(X(-0.01), h * 0.6); k.fill(); }
  // the mirror, up in the middle
  const mx = w * 0.56, mw = w * 0.085, mh = h * 0.052; k.fillRect(mx - w * 0.006, -1, w * 0.012, h * 0.02);
  k.beginPath(); k.roundRect(mx - mw, h * 0.014, mw * 2, mh * 1.35, mh * 0.5); k.fill();
  const g = k.createLinearGradient(0, h * 0.02, 0, h * 0.08); g.addColorStop(0, v.light.sky[0]); g.addColorStop(0.55, v.light.sky[1]); g.addColorStop(0.56, dark ? "#20242e" : "#7b7f86"); g.addColorStop(1, dark ? "#181b22" : "#63676e");
  k.fillStyle = g; k.beginPath(); k.roundRect(mx - mw * 0.94, h * 0.021, mw * 1.88, mh * 1.08, mh * 0.4); k.fill();
}

function viewOf(ctx: Ctx, c: Clip, t: number, w: number, h: number): View {
  const me = own(c, t), slow = (own(c, t + 0.15).v - own(c, t - 0.15).v) / 0.3; // the nose goes down a little when it brakes
  return new View(ctx, w, h, LIGHTS[c.light], c.bends, me.s, me.x + 0.32, clamp(-slow, -2, 5) * 0.0016 + Math.sin(t * 7.3) * Math.min(1, me.v / 8) * 0.0005, t);
}

/** The picture of clip `c` at second `t`, in a box of w by h. */
export function scene(ctx: Ctx, c: Clip, t: number, w: number, h: number) {
  ctx.save(); ctx.beginPath(); ctx.rect(0, 0, w, h); ctx.clip(); ctx.lineJoin = "round";
  const v = viewOf(ctx, c, t, w, h), { light } = v;
  sky(v, c); ground(v, c);
  if (light.night) pools(v, c);
  const all: [number, () => void][] = [];
  for (const it of items(c)) if (it.end > v.s + 0.5 && it.s < v.s + 190) all.push([it.end - v.s, () => it.draw(v)]);
  for (const a of c.actors) {
    if (!shows(a, t)) continue;
    const p = where(a, t), far = SIZE[a.kind][0];
    if (p.s + far < v.s + 0.5 || p.s - far > v.s + 190) continue;
    const fr = v.frame(p.x, p.s, p.yaw), o = look(a, t);
    shadow(v, a, p);
    if (light.night && a.go !== 0 && MOTOR.has(a.kind)) beam(v, fr, far);
    if (light.wet && o.lamps) for (const n of [-0.7, 0.7]) { const back = Math.abs(p.yaw) < 1.5; shine(v, fr(back ? -far : far, n, 0), back ? "#ff3020" : "#fff0c8", back ? (o.brake ? 0.55 : 0.2) : 0.3, 0.4); }
    all.push([p.s - v.s - (a.kind === "person" ? 0.4 : 0), () => MOVERS[a.kind](v, fr, light.night && MOTOR.has(a.kind) ? { ...o, lamps: a.go !== 0 || !!o.brake } : o, p)]);
  }
  all.sort((a, b) => b[0] - a[0]);
  for (const [, draw] of all) draw();
  if (light.rain) { ctx.fillStyle = "rgba(174,185,189,.08)"; ctx.fillRect(0, 0, w, h); rain(v); }
  cab(v, c);
  ctx.restore();
}
const MOTOR = new Set(["car", "van", "bus", "lorry", "tractor"]);

/** Where a hazard is in the picture: the middle and half the size of a ring around all of it, or nothing while it is out of sight. */
export function spot(c: Clip, hazard: Hazard, t: number, w: number, h: number): { x: number; y: number; rx: number; ry: number } | undefined {
  const v = viewOf(undefined as unknown as Ctx, c, t, w, h), xs: number[] = [], ys: number[] = [];
  for (const a of c.actors) {
    if (!a.id || !hazard.who.includes(a.id) || !shows(a, t)) continue;
    const p = where(a, t), [l, wide, high] = SIZE[a.kind], fr = v.frame(p.x, p.s, p.yaw), top = a.look?.tall ?? high, reach = a.door ? 1 : 0;
    for (const i of [-l, l]) for (const j of [-wide, wide + reach]) for (const y of [0, top]) { const q = fr(i, j, y); if (q[2] < 1.2) return; const [x, Y] = v.out(q); xs.push(x); ys.push(Y); }
  }
  if (!xs.length) return;
  const x0 = Math.min(...xs), x1 = Math.max(...xs), y0 = Math.min(...ys), y1 = Math.max(...ys);
  if (x1 < 0 || x0 > w) return;
  return { x: (x0 + x1) / 2, y: (y0 + y1) / 2, rx: Math.max(w * 0.022, (x1 - x0) * 0.62), ry: Math.max(w * 0.022, (y1 - y0) * 0.62) };
}
