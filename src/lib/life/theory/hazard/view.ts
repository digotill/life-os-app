// The small painter behind the clips: a point in metres comes in, a flat piece of coloured paper on the canvas goes out.
// Camera space: x to the right, y up, z away from the eye. The road may bend, the eye always looks along it.
import type { Bend } from "./move";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { clamp, side } from "./move.ts";

export type P3 = [number, number, number];
export type Light = {
  sky: [string, string]; haze: string; far: number; sun: P3; tint: P3;
  hills: [string, string]; night?: boolean; rain?: boolean; wet?: boolean; shadow: number;
};
export type Ctx = CanvasRenderingContext2D;

const NEAR = 0.35;
export const EYE = 1.45;
const rgbOf = new Map<string, P3>();
export function rgb(c: string): P3 {
  let v = rgbOf.get(c);
  if (!v) { const n = parseInt(c.slice(1), 16); v = [n >> 16, (n >> 8) & 255, n & 255]; rgbOf.set(c, v); }
  return v;
}
const unit = (a: P3): P3 => { const l = Math.hypot(...a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };

/** A point on a thing of its own: metres forward, to its right, and up. */
export type Frame = (l: number, w: number, y: number) => P3;
/** A ring of corners at one height. A body is a few rings on top of each other. */
export type Ring = [number, number, number][];

export class View {
  ctx: Ctx; w: number; h: number; f: number; cx: number; cy: number;
  light: Light; s: number; x: number; t: number;
  bends: Bend[]; own: [number, number]; nod: number;
  tones = new Map<string, string>();

  constructor(ctx: Ctx, w: number, h: number, light: Light, bends: Bend[], s: number, x: number, nod: number, t: number) {
    this.ctx = ctx; this.w = w; this.h = h; this.f = w * 1.12; this.cx = w / 2; this.cy = h * 0.43;
    this.light = light; this.bends = bends; this.s = s; this.x = x; this.nod = nod; this.t = t;
    this.own = side(bends, s);
    const sun = unit(light.sun), [, turn] = this.own; // the sun stays where it is when the road turns
    this.sun = [sun[0] * Math.cos(turn) - sun[2] * Math.sin(turn), sun[1], sun[2] * Math.cos(turn) + sun[0] * Math.sin(turn)];
  }
  sun: P3;

  pt(x: number, y: number, s: number): P3 {
    const z = s - this.s;
    if (!this.bends.length) return [x - this.x, y - EYE + z * this.nod, z];
    const [at, to] = side(this.bends, s);
    const k = to - this.own[1]; // what stands beside the road there turns with it
    return [at - this.own[0] - this.own[1] * z + x - this.x, y - EYE + z * this.nod, z - x * Math.sin(k)];
  }
  out(p: P3): [number, number] { const k = this.f / p[2]; return [this.cx + p[0] * k, this.cy - p[1] * k]; }

  frame(x: number, s: number, yaw: number): Frame {
    const c = Math.cos(yaw), n = Math.sin(yaw);
    return (l, w, y) => this.pt(x + w * c + l * n, y, s + l * c - w * n);
  }

  /** The colour as it looks out there: in the light, in the haze, in the beam of the headlamps. */
  tone(col: string, shade: number, p: P3): string {
    const L = this.light, z = Math.max(0, p[2]);
    const haze = L.night ? 0 : Math.round((1 - Math.exp(-((z / L.far) ** 1.3))) * 24);
    const beam = L.night ? Math.round(10 * clamp(z / 5, 0.35, 1) * Math.exp(-((z / 46) ** 2)) * Math.exp(-(((p[0] + 0.3) / (3 + z * 0.3)) ** 2))) : 0;
    const sh = Math.round(shade * 40);
    const id = `${col}${sh},${haze},${beam}`;
    let v = this.tones.get(id);
    if (!v) {
      const c = rgb(col), hz = rgb(L.haze), k = haze / 24, m = sh / 40;
      const one = (i: 0 | 1 | 2) => Math.round(clamp(c[i] * m * (L.night ? L.tint[i] + (beam / 10) * [0.62, 0.57, 0.44][i] : L.tint[i]) * (1 - k) + hz[i] * k, 0, 255));
      v = `rgb(${one(0)},${one(1)},${one(2)})`;
      this.tones.set(id, v);
    }
    return v;
  }

  /** The path of a flat shape, cut where it goes behind the eye. */
  path(pts: P3[]): boolean {
    let p = pts;
    if (pts.some((q) => q[2] < NEAR)) {
      p = [];
      for (let i = 0; i < pts.length; i++) {
        const a = pts[i], b = pts[(i + 1) % pts.length];
        if (a[2] >= NEAR) p.push(a);
        if (a[2] >= NEAR !== b[2] >= NEAR) { const u = (NEAR - a[2]) / (b[2] - a[2]); p.push([a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u, NEAR]); }
      }
    }
    if (p.length < 3) return false;
    const c = this.ctx;
    c.beginPath();
    for (let i = 0; i < p.length; i++) { const [x, y] = this.out(p[i]); if (i) c.lineTo(x, y); else c.moveTo(x, y); }
    c.closePath();
    return true;
  }
  /** A flat shape. `raw` is a colour that makes its own light, or a see-through one. */
  face(pts: P3[], col: string, shade = 1, raw = false) {
    if (!this.path(pts)) return;
    this.ctx.fillStyle = raw ? col : this.tone(col, shade, pts[0]);
    this.ctx.fill();
  }
  shade(pts: P3[], from?: P3): { on: boolean; shade: number } {
    const [a, b, c] = pts;
    const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]], v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = unit([u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]);
    const dot = (p: P3, q: P3) => p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    if (from ? dot(n, [a[0] - from[0], a[1] - from[1], a[2] - from[2]]) < 0 : dot(n, a) > 0) n = [-n[0], -n[1], -n[2]];
    return { on: dot(n, a) < 0, shade: 0.76 + 0.3 * Math.max(0, dot(n, this.sun)) + 0.05 * n[1] };
  }

  /** A body out of rings. What it gives back puts a small shape on one of its sides. */
  loft(fr: Frame, rings: Ring[], cols: string[], cap?: string) {
    const R = rings.map((r) => r.map(([l, w, y]) => fr(l, w, y)));
    const n = R[0].length, all = R.flat();
    const mid: P3 = [0, 1, 2].map((i) => all.reduce((a, p) => a + p[i], 0) / all.length) as P3;
    const seen: { on: boolean; shade: number }[][] = [];
    for (let j = 0; j < R.length - 1; j++) {
      seen.push([]);
      for (let i = 0; i < n; i++) {
        const k = (i + 1) % n, q = [R[j][i], R[j][k], R[j + 1][k], R[j + 1][i]], s = this.shade(q, mid);
        seen[j].push(s);
        if (s.on) this.face(q, cols[j % cols.length], s.shade);
      }
    }
    if (cap) { const top = R[R.length - 1], s = this.shade(top, mid); if (s.on) this.face(top, cap, s.shade); }
    const mix = (a: P3, b: P3, u: number): P3 => [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u];
    const at = (j: number, i: number, u: number, v: number) => mix(mix(R[j][i], R[j][(i + 1) % n], u), mix(R[j + 1][i], R[j + 1][(i + 1) % n], u), v);
    return {
      on: (j: number, i: number) => seen[j][i].on,
      at,
      put: (j: number, i: number, u0: number, u1: number, v0: number, v1: number, col: string, raw = false) => {
        if (!seen[j][i].on) return;
        this.face([at(j, i, u0, v0), at(j, i, u1, v0), at(j, i, u1, v1), at(j, i, u0, v1)], col, seen[j][i].shade, raw);
      },
    };
  }

  /** A round stick, such as an arm. */
  stick(a: P3, b: P3, thick: number, col: string, shade = 1, raw = false) {
    if (a[2] < 0.6 || b[2] < 0.6) return;
    const c = this.ctx, [x1, y1] = this.out(a), [x2, y2] = this.out(b);
    c.beginPath(); c.moveTo(x1, y1); c.lineTo(x2 + 0.01, y2);
    c.lineWidth = Math.max(0.5, (thick * this.f * 2) / (a[2] + b[2])); c.lineCap = "round";
    c.strokeStyle = raw ? col : this.tone(col, shade, a); c.stroke();
  }
  ball(p: P3, r: number, col: string, shade = 1, raw = false) {
    if (p[2] < 0.6) return;
    const c = this.ctx, [x, y] = this.out(p);
    c.beginPath(); c.arc(x, y, Math.max(0.3, (r * this.f) / p[2]), 0, Math.PI * 2);
    c.fillStyle = raw ? col : this.tone(col, shade, p); c.fill();
  }
  /** Light around a lamp. */
  glow(p: P3, r: number, col: string, a: number) {
    if (p[2] < 0.8 || a <= 0) return;
    const c = this.ctx, [x, y] = this.out(p), R = Math.max(2, Math.min((r * this.f) / p[2], this.w * 0.5)), [q, g, b] = rgb(col);
    if (x < -R || x > this.w + R) return;
    const grad = c.createRadialGradient(x, y, 0, x, y, R);
    grad.addColorStop(0, `rgba(${q},${g},${b},${a})`); grad.addColorStop(0.3, `rgba(${q},${g},${b},${a * 0.35})`); grad.addColorStop(1, `rgba(${q},${g},${b},0)`);
    c.save(); c.globalCompositeOperation = "lighter"; c.fillStyle = grad; c.fillRect(x - R, y - R, R * 2, R * 2); c.restore();
  }
  /** A wheel: the tread, then its outer side. `out` is the side it shows, -1 left or 1 right. */
  wheel(fr: Frame, l: number, w: number, r: number, wide: number, hub: string, turn = 0) {
    const N = 16, ring = (at: number, q: number) => Array.from({ length: N }, (_, i) => fr(l + Math.cos((i / N) * 6.2832) * q, at, r + Math.sin((i / N) * 6.2832) * q));
    const outer = w + (Math.sign(w) * wide) / 2, inner = w - (Math.sign(w) * wide) / 2, A = ring(outer, r), B = ring(inner, r);
    if (A.some((p) => p[2] < 0.6) || B.some((p) => p[2] < 0.6)) return;
    const c = this.ctx;
    const flat = hull([...A, ...B].map((p) => this.out(p)));
    c.beginPath(); flat.forEach(([x, y], i) => (i ? c.lineTo(x, y) : c.moveTo(x, y))); c.closePath();
    c.fillStyle = this.tone("#26272b", 1, A[0]); c.fill();
    this.disc(fr, l, w, r, wide, hub, turn);
  }
  /** Only the outer side of a wheel: it lies over the body, the tread lies under it. */
  disc(fr: Frame, l: number, w: number, r: number, wide: number, hub: string, turn = 0) {
    const N = 16, out = w + (Math.sign(w) * wide) / 2, ring = (q: number) => Array.from({ length: N }, (_, i) => fr(l + Math.cos((i / N) * 6.2832) * q, out, r + Math.sin((i / N) * 6.2832) * q)), A = ring(r);
    if (A.some((p) => p[2] < 0.6)) return;
    const s = this.shade([A[0], A[4], A[9]], fr(l, 0, r));
    if (!s.on) return;
    this.face(A, "#2d2e33", 1); this.face(ring(r * 0.64), hub, s.shade); this.face(ring(r * 0.2), "#5b5e66", 1);
    if (A[0][2] < 45) for (let i = 0; i < 5; i++) { const a = turn + i * 1.2566, at = (q: number, d: number) => fr(l + Math.cos(a + d) * r * q, out, r + Math.sin(a + d) * r * q); this.face([at(0.55, -0.2), at(0.55, 0.2), at(0.25, 0)], "#7d828c", s.shade); }
  }

  /** A strip on the ground that follows the road, from x1 to x2 (they may change along it). */
  strip(x1: number | ((s: number) => number), x2: number | ((s: number) => number), a: number, b: number, col: string, shade = 1, raw = false) {
    const from = Math.max(a, this.s + 0.5), to = Math.min(b, this.s + 260);
    if (to <= from) return;
    const at: number[] = [from];
    if (this.bends.length || typeof x1 !== "number" || typeof x2 !== "number") for (let z = from - this.s; z < to - this.s;) { z += Math.max(0.8, z * 0.09); at.push(Math.min(z + this.s, to)); }
    else at.push(to);
    const X = (x: number | ((s: number) => number), s: number) => (typeof x === "number" ? x : x(s));
    const left = at.map((s) => this.pt(X(x1, s), 0, s)), right = at.map((s) => this.pt(X(x2, s), 0, s)).reverse();
    if (!this.path([...left, ...right])) return;
    if (raw) this.ctx.fillStyle = col;
    else {
      // near and far in one piece of paper: the haze and the lamps come in as a gradient down the picture
      const y0 = this.out(this.pt(0, 0, to))[1], g = this.ctx.createLinearGradient(0, Math.min(y0, this.h - 1), 0, this.h);
      const span = this.h - Math.min(y0, this.h - 1);
      for (const z of [to - this.s, 90, 55, 34, 22, 14, 9, 6, 4]) {
        if (z > to - this.s) continue;
        const p: P3 = [this.light.night ? clamp(this.x, X(x1, this.s + z), X(x2, this.s + z)) - this.x : 0, -EYE, z], y = this.out([0, -EYE + z * this.nod, z])[1];
        g.addColorStop(clamp((y - Math.min(y0, this.h - 1)) / span, 0, 1), this.tone(col, shade, p));
      }
      this.ctx.fillStyle = g;
    }
    this.ctx.fill();
  }
}

/** The outline around a set of points. */
export function hull(p: [number, number][]): [number, number][] {
  const s = [...p].sort((a, b) => a[0] - b[0] || a[1] - b[1]), turn = (o: number[], a: number[], b: number[]) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
  const half = (q: [number, number][]) => { const h: [number, number][] = []; for (const v of q) { while (h.length > 1 && turn(h[h.length - 2], h[h.length - 1], v) <= 0) h.pop(); h.push(v); } h.pop(); return h; };
  return [...half(s), ...half([...s].reverse())];
}

/** Eight corners: a box seen from above with its corners cut off. Side 0 is the back, 2 the right, 4 the front, 6 the left; the odd ones are the corners. */
export const box = (l0: number, l1: number, w: number, c: number, y: number): Ring =>
  [[l0, -w + c, y], [l0, w - c, y], [l0 + c, w, y], [l1 - c, w, y], [l1, w - c, y], [l1, -w + c, y], [l1 - c, -w, y], [l0 + c, -w, y]];
