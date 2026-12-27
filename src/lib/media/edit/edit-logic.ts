// The numbers behind the photo editor. No Tauri or $lib imports, so `npm test` runs it.
// An edit is a recipe, never pixels: the picture on the screen and the one that is saved are both made from it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { cutOf, turnLeft, turnRight, WHOLE, type Frame, type Grip } from "../crop-logic.ts";

/** A place in the plane, as a canvas has it: x' = a x + c y + e, y' = b x + d y + f. */
export type Mat = [number, number, number, number, number, number];
export type Point = [number, number];

export const LIGHTS = ["exposure", "contrast", "highlights", "shadows", "whites", "blacks", "warmth", "tint", "saturation", "vibrance", "clarity", "sharpness", "vignette", "grain"] as const;
export type Light = (typeof LIGHTS)[number];
export type Lights = Record<Light, number>; // each -100 to 100, 0 changes nothing

export type Kind = "pen" | "marker" | "arrow" | "line" | "box" | "oval" | "text" | "step" | "hide";
/** One thing on the picture. Its points are in the px of the picture, as it stood when the mark was made; `m` leads from there to the picture itself, so a
    later crop or turn takes the mark along. */
export type Mark = { id: number; kind: Kind; m: Mat; pts: Point[]; size: number; color: string; /** a box or oval that is full, a text on a plate */ full?: boolean; text?: string; font?: Font; hide?: Hide };
export type Font = "sans" | "hand" | "serif";
export type Hide = "pixel" | "blur" | "black";
export type Mat_ = "none" | "white" | "black" | "own" | "dawn" | "sea" | "leaf" | "plum";
export type Mount = { back: Mat_; pad: number; round: number; shade: number; shape: string };
export type Edit = { turn: number; flipX: boolean; flipY: boolean; tilt: number; frame: Frame; light: Lights; look: string; much: number; marks: Mark[]; mount: Mount; /** the width that is saved, as a part of the full one */ scale: number };

export const noLight = (): Lights => Object.fromEntries(LIGHTS.map((k) => [k, 0])) as Lights;
export const NONE: Edit = { turn: 0, flipX: false, flipY: false, tilt: 0, frame: { ...WHOLE }, light: noLight(), look: "", much: 100, marks: [], mount: { back: "none", pad: 6, round: 20, shade: 50, shape: "" }, scale: 1 };

const keep = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));
const near = (a: number, b: number) => Math.abs(a - b) < 0.002;

/** Whether saving would make the same picture again. */
export const plain = (e: Edit) => !e.turn && !e.flipX && !e.flipY && !e.tilt && near(e.frame.x, 0) && near(e.frame.y, 0) && near(e.frame.w, 1) && near(e.frame.h, 1)
  && LIGHTS.every((k) => !e.light[k]) && (!e.look || !e.much) && !e.marks.length && e.mount.back === "none" && e.scale === 1;

// ---- The way of the picture onto the screen ----

export const times = (p: Mat, q: Mat): Mat => [p[0] * q[0] + p[2] * q[1], p[1] * q[0] + p[3] * q[1], p[0] * q[2] + p[2] * q[3], p[1] * q[2] + p[3] * q[3], p[0] * q[4] + p[2] * q[5] + p[4], p[1] * q[4] + p[3] * q[5] + p[5]];
export function back(m: Mat): Mat {
  const d = m[0] * m[3] - m[1] * m[2];
  return [m[3] / d, -m[1] / d, -m[2] / d, m[0] / d, (m[2] * m[5] - m[3] * m[4]) / d, (m[1] * m[4] - m[0] * m[5]) / d];
}
export const at = (m: Mat, [x, y]: Point): Point => [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]];
/** How much larger it draws. */
export const zoomOf = (m: Mat) => Math.sqrt(Math.abs(m[0] * m[3] - m[1] * m[2]));

/** The picture after its quarter turns. */
export const shapeOf = (w: number, h: number, turn: number) => (turn % 2 ? { w: h, h: w } : { w, h });
/** How much a leaning picture has to grow, so that no empty corner shows. */
export function growth(w: number, h: number, tilt: number) {
  const a = (Math.abs(tilt) * Math.PI) / 180, c = Math.cos(a), s = Math.sin(a);
  return Math.max(c + (h / w) * s, c + (w / h) * s);
}
/** From the picture (w x h) to all of it turned, leaned and mirrored, before the cut. */
export function wholeWay(w: number, h: number, e: Pick<Edit, "turn" | "tilt" | "flipX" | "flipY">): Mat {
  const s = shapeOf(w, h, e.turn), g = growth(s.w, s.h, e.tilt), a = (e.tilt * Math.PI) / 180, c = Math.cos(a) * g, n = Math.sin(a) * g;
  const [qc, qs] = [[1, 0], [0, 1], [-1, 0], [0, -1]][e.turn % 4];
  let m: Mat = times([qc, qs, -qs, qc, 0, 0], [1, 0, 0, 1, -w / 2, -h / 2]);
  m = times([c, n, -n, c, 0, 0], m);
  return times([e.flipX ? -1 : 1, 0, 0, e.flipY ? -1 : 1, s.w / 2, s.h / 2], m);
}
/** The size of the finished picture in its full quality, and the way onto it. A leaning one is not blown up: it gets a little smaller instead. */
export function cut(w: number, h: number, e: Edit): { w: number; h: number; way: Mat } {
  const g = growth(shapeOf(w, h, e.turn).w, shapeOf(w, h, e.turn).h, e.tilt), c = cutOf(w, h, e.turn, e.frame), k = 1 / g;
  return { w: Math.max(1, Math.round(c.w * k)), h: Math.max(1, Math.round(c.h * k)), way: times([k, 0, 0, k, -c.x * k, -c.y * k], wholeWay(w, h, e)) };
}

// ---- Turning and mirroring: what the eye sees turns, whatever was done before ----

export const turned = (e: Edit, right: boolean): Edit => ({ ...e, turn: (e.turn + (right ? 1 : 3)) % 4, flipX: e.flipY, flipY: e.flipX, frame: right ? turnRight(e.frame) : turnLeft(e.frame) });
export const mirrored = (e: Edit, across: boolean): Edit => ({ ...e, ...(across ? { flipX: !e.flipX, frame: { ...e.frame, x: 1 - e.frame.x - e.frame.w } } : { flipY: !e.flipY, frame: { ...e.frame, y: 1 - e.frame.y - e.frame.h } }) });

// ---- A frame of one shape. `r` is its width / height in the numbers of a frame, where the whole picture is 1 x 1 ----

/** The largest frame of this shape, as near to the middle of the old one as it goes. */
export function shaped(f: Frame, r: number): Frame {
  const w = Math.min(1, r), h = w / r;
  return { x: keep(f.x + f.w / 2 - w / 2, 0, 1 - w), y: keep(f.y + f.h / 2 - h / 2, 0, 1 - h), w, h };
}
/** A pull that keeps the shape: a corner leaves the opposite one where it is, a side the middle of the other two. */
export function pullShaped(f: Frame, grip: Grip, dx: number, dy: number, least: { w: number; h: number }, r: number): Frame {
  if (!grip) return { ...f, x: keep(f.x + dx, 0, 1 - f.w), y: keep(f.y + dy, 0, 1 - f.h) };
  const l = grip.includes("w"), e = grip.includes("e"), n = grip.includes("n"), s = grip.includes("s");
  const byW = l ? -dx : e ? dx : 0, byH = (n ? -dy : s ? dy : 0) * r, cx = f.x + f.w / 2, cy = f.y + f.h / 2;
  const roomW = l ? f.x + f.w : e ? 1 - f.x : 2 * Math.min(cx, 1 - cx), roomH = n ? f.y + f.h : s ? 1 - f.y : 2 * Math.min(cy, 1 - cy);
  const most = Math.min(roomW, roomH * r), w = keep(f.w + (Math.abs(byW) > Math.abs(byH) ? byW : byH), Math.min(Math.max(least.w, least.h * r), most, f.w), most), h = w / r;
  return { x: l ? f.x + f.w - w : e ? f.x : cx - w / 2, y: n ? f.y + f.h - h : s ? f.y : cy - h / 2, w, h };
}
/** "16:9" as a number, 0 for none. */
export const ratioOf = (s: string) => { const [a, b] = s.split(":").map(Number); return a && b ? a / b : 0; };

// ---- Steps back and forward ----

/** All steps of one edit. Moving one slider is one step, however long it takes: the same `what` within a second goes into the last one. */
export class Steps {
  past: Edit[] = [];
  next: Edit[] = [];
  #what = "";
  #when = 0;
  note(was: Edit, what: string, now: number) {
    if (!what || what !== this.#what || now - this.#when > 1000) { this.past.push(was); if (this.past.length > 200) this.past.shift(); }
    this.#what = what; this.#when = now; this.next = [];
  }
  /** The next change is a step of its own. */
  rest() { this.#what = ""; }
  go(now: Edit, to: "past" | "next"): Edit {
    const e = this[to].pop();
    if (!e) return now;
    this[to === "past" ? "next" : "past"].push(now);
    this.rest();
    return e;
  }
}

// ---- Auto: what the light of this picture lacks ----

const linear = (v: number) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
/** From the pixels of a small copy (r, g, b, a). A picture that is fine gets nearly nothing. */
export function auto(px: ArrayLike<number>): Partial<Lights> {
  const count = new Uint32Array(256);
  let n = 0;
  for (let i = 0; i < px.length; i += 4) if (px[i + 3] > 8) { count[Math.round(0.2126 * px[i] + 0.7152 * px[i + 1] + 0.0722 * px[i + 2])]++; n++; }
  if (!n) return {};
  const part = (p: number) => { let s = 0; for (let v = 0; v < 256; v++) if ((s += count[v]) >= p * n) return v / 255; return 1; };
  const lo = part(0.005), mid = part(0.5), hi = part(0.995);
  if (hi - lo < 0.02) return {}; // one flat colour
  const whole = (v: number) => Math.round(v) || 0;
  const ev = keep(Math.log2(linear(0.45) / Math.max(linear(mid), 0.002)), -1, 1.4) * 0.45;
  const top = Math.min(1, hi * 2 ** (ev / 2.2));
  return { exposure: whole(ev * 50), whites: whole(keep(((0.97 - top) / 0.3) * 100, 0, 60)), blacks: whole(-keep((lo / 0.15) * 70, 0, 60)), shadows: whole(keep((0.4 - mid) * 90, 0, 30)), highlights: whole(-keep((part(0.9) - 0.8) * 160, 0, 30)), vibrance: 15 };
}

// ---- Marks ----

/** The straight box around points. */
export function around(pts: Point[]) {
  const xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]), x = Math.min(...xs), y = Math.min(...ys);
  return { x, y, w: Math.max(...xs) - x, h: Math.max(...ys) - y };
}
export const LINE = 1.22; // one line of text, in sizes
/** Where a mark lies, in its own px. The width of a text is measured by who draws it. */
export function boxOf(k: Mark, wide = 0) {
  const [x, y] = k.pts[0];
  if (k.kind === "text") return { x, y, w: Math.max(wide, k.size * 0.4), h: k.size * LINE * (k.text ?? "").split("\n").length };
  if (k.kind === "step") return { x: x - k.size, y: y - k.size, w: k.size * 2, h: k.size * 2 };
  return around(k.pts);
}
function off([x, y]: Point, [ax, ay]: Point, [bx, by]: Point) {
  const dx = bx - ax, dy = by - ay, t = keep(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1), 0, 1);
  return Math.hypot(x - ax - t * dx, y - ay - t * dy);
}
/** Whether a press at `p` (px of the mark) holds it. `slack`: how far beside still counts. An empty box is held at its line only: one draws inside of it. */
export function hits(k: Mark, p: Point, slack: number, wide = 0): boolean {
  const b = boxOf(k, wide), inside = (m: number) => p[0] >= b.x - m && p[0] <= b.x + b.w + m && p[1] >= b.y - m && p[1] <= b.y + b.h + m, r = k.size / 2 + slack;
  if (k.kind === "step") return Math.hypot(p[0] - k.pts[0][0], p[1] - k.pts[0][1]) <= k.size + slack;
  if (k.kind === "text" || k.kind === "hide" || (k.kind === "box" && k.full)) return inside(slack);
  if (k.kind === "box") return inside(r) && !inside(-r);
  if (k.kind === "oval") {
    const rx = b.w / 2, ry = b.h / 2, d = Math.hypot((p[0] - b.x - rx) / (rx || 1), (p[1] - b.y - ry) / (ry || 1)), m = r / (Math.min(rx, ry) || 1);
    return k.full ? d <= 1 + m : Math.abs(d - 1) <= m;
  }
  return k.pts.some((q, i) => (i ? off(p, k.pts[i - 1], q) : Math.hypot(p[0] - q[0], p[1] - q[1])) <= r);
}
export const moved = (k: Mark, dx: number, dy: number): Mark => ({ ...k, pts: k.pts.map(([x, y]) => [x + dx, y + dy]) });
/** What can be pulled: both ends of a line, the four corners of a box. */
export function grips(k: Mark): Point[] {
  if (k.kind === "line" || k.kind === "arrow") return k.pts;
  if (k.kind !== "box" && k.kind !== "oval" && k.kind !== "hide") return [];
  const b = boxOf(k);
  return [[b.x, b.y], [b.x + b.w, b.y], [b.x + b.w, b.y + b.h], [b.x, b.y + b.h]];
}
/** Grip `n` of the mark goes to `p`. */
export function pulled(k: Mark, n: number, p: Point): Mark {
  if (k.kind === "line" || k.kind === "arrow") return { ...k, pts: k.pts.map((q, i) => (i === n ? p : q)) };
  return { ...k, pts: [grips(k)[(n + 2) % 4], p] };
}
/** The number of the next step on the picture. */
export const nextStep = (marks: Mark[]) => String(1 + Math.max(0, ...marks.filter((k) => k.kind === "step").map((k) => Number(k.text) || 0)));

// ---- The mount around a picture ----

/** The size with the mount, and where the picture stands on it. `pad` is per cent of its longer side; `shape` is "16:9" or "" for the picture's own. */
export function mounted(w: number, h: number, m: Mount): { w: number; h: number; x: number; y: number } {
  if (m.back === "none") return { w, h, x: 0, y: 0 };
  const p = (Math.max(w, h) * m.pad) / 100, r = ratioOf(m.shape);
  let W = w + 2 * p, H = h + 2 * p;
  if (r) { if (W / H < r) W = H * r; else H = W / r; }
  W = Math.round(W); H = Math.round(H);
  return { w: W, h: H, x: Math.round((W - w) / 2), y: Math.round((H - h) / 2) };
}
