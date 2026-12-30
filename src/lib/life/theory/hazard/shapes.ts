// What moves in a clip: cars, a bus, people, a cyclist, a horse. Each stands in its own frame, so it can be seen from any side.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { box, type Frame, type P3, type View } from "./view.ts";
// @ts-expect-error the same
import { clamp, type Place } from "./move.ts";

/** How a thing looks at this moment. */
export type Look = {
  paint?: string; trousers?: string; skin?: string; hair?: string; bag?: string; tall?: number; long?: boolean; helmet?: string;
  brake?: boolean; left?: boolean; right?: boolean; lamps?: boolean; door?: number; arm?: number; turn?: number; umbrella?: string; seed?: number; run?: boolean; dog?: boolean; pram?: boolean;
};

const GLASS = "#4d6474", DARK = "#2b2d33";
const blink = (t: number) => (t * 1.5) % 1 < 0.55;

type Body = ReturnType<View["loft"]>;
/** The lamps of a car, on the cut corners of its body. */
function lamps(v: View, b: Body, j: number, o: Look, lo: number, hi: number, tail = "#a8262c") {
  const night = !!v.light.night, on = !!o.lamps, orange = blink(v.t) ? "#ffab1a" : "#a86a24";
  for (const right of [true, false]) {
    const i = right ? 1 : 7, u = right ? [0.1, 1] : [0, 0.9], sig = right ? o.right : o.left;
    if (b.on(j, i)) {
      b.put(j, i, u[0], u[1], lo, hi, o.brake ? "#ff2a22" : on ? "#d9322f" : tail, !!o.brake || on);
      b.put(j, i, right ? 0.45 : 0, right ? 1 : 0.55, lo, lo + (hi - lo) * 0.42, sig ? orange : "#c2762c", !!sig);
      const p = b.at(j, i, 0.5, (lo + hi) / 2);
      if (o.brake) v.glow(p, Math.max(night ? 1.3 : 0.75, p[2] * 0.02), "#ff3020", night ? 0.75 : 0.55); else if (on) v.glow(p, 0.5, "#ff3020", 0.4);
      if (sig && blink(v.t)) v.glow(p, Math.max(night ? 1.4 : 1, p[2] * 0.032), "#ffa21a", 0.85);
    }
    const k = right ? 3 : 5, q = right ? [0, 0.95] : [0.05, 1];
    if (b.on(j, k)) {
      b.put(j, k, q[0], q[1], lo, hi, on ? "#fff8e0" : "#e9eef0", on);
      b.put(j, k, right ? 0 : 0.7, right ? 0.3 : 1, lo, hi, sig ? orange : "#d99a4a", !!sig);
      const p = b.at(j, k, 0.5, (lo + hi) / 2);
      if (on) v.glow(p, night ? 2.4 : 0.8, "#fff0c8", night ? 0.8 : 0.5);
      if (sig && blink(v.t)) v.glow(p, night ? 1.5 : 1, "#ffa21a", 0.8);
    }
  }
}

function car(v: View, fr: Frame, o: Look, p: Place) {
  const paint = o.paint ?? "#c8553d", near = fr(0, 0, 0.6)[2] < 60, turn = -p.d / 0.32;
  const each = (f: (l: number, w: number) => void) => { for (const w of [-0.79, 0.79]) for (const l of [1.28, -1.28]) f(l, w); };
  each((l, w) => v.wheel(fr, l, w, 0.33, 0.2, "#b9bdc4", turn));
  // the dark room under it
  v.loft(fr, [box(-1.85, 1.85, 0.72, 0.1, 0.16), box(-1.95, 1.95, 0.8, 0.2, 0.32)], [DARK]);
  const b = v.loft(fr, [box(-2.02, 2.02, 0.84, 0.26, 0.3), box(-2.08, 2.08, 0.89, 0.28, 0.58), box(-2.0, 1.98, 0.85, 0.28, 0.93)], [paint], paint);
  const mirrors = (front: boolean) => { if (near) for (const side of [1, -1]) if (b.on(0, side > 0 ? 2 : 6) === front) v.stick(fr(0.72, side * 0.84, 0.98), fr(0.72, side * 0.98, 1.0), 0.14, paint, 0.9); };
  mirrors(false);
  const c = v.loft(fr, [box(-1.86, 1.02, 0.79, 0.16, 0.91), box(-1.42, 0.28, 0.62, 0.14, 1.44)], [GLASS], paint);
  // glass catches the sky, the posts are of the paint
  c.put(0, 0, 0.12, 0.42, 0.12, 0.8, "#7e98a6"); c.put(0, 4, 0.55, 0.85, 0.1, 0.85, "#7e98a6");
  for (const i of [1, 3, 5, 7]) c.put(0, i, 0, 1, 0, 1, paint);
  for (const i of [2, 6]) { c.put(0, i, 0.46, 0.51, 0, 1, paint); c.put(0, i, i === 2 ? 0 : 0.88, i === 2 ? 0.12 : 1, 0, 1, paint); c.put(0, i, 0, 1, 0.88, 1, paint); }
  c.put(0, 0, 0, 1, 0.9, 1, paint); c.put(0, 4, 0, 1, 0.92, 1, paint);
  each((l, w) => v.disc(fr, l, w, 0.33, 0.21, "#b9bdc4", turn));
  if (near) {
    for (const i of [2, 6]) { b.put(1, i, 0.47, 0.475, 0, 1, DARK); b.put(0, i, 0.47, 0.475, 0, 1, DARK); b.put(1, i, 0.36, 0.43, 0.7, 0.8, DARK); }
    b.put(0, 0, 0.02, 0.98, 0, 0.34, DARK); b.put(0, 4, 0.02, 0.98, 0, 0.3, DARK);
    b.put(1, 4, 0.1, 0.9, 0.12, 0.5, DARK);
  }
  b.put(1, 0, 0.32, 0.68, 0.12, 0.46, "#f2c531"); b.put(0, 4, 0.33, 0.67, 0.42, 0.82, "#f4f4ee");
  lamps(v, b, 1, o, 0.22, 0.8);
  if (o.brake && b.on(1, 0)) c.put(0, 0, 0.4, 0.6, 0.86, 0.93, "#ff2a22", true);
  mirrors(true);
  if (o.door) {
    const a = o.door, hx = 0.78, hw = 0.87, on = (r: number, y: number): P3 => fr(hx - Math.cos(a) * r, hw + Math.sin(a) * r, y);
    v.face([on(0, 0.34), on(1.12, 0.34), on(1.12, 0.94), on(0, 0.94)], paint, 0.86);
    v.face([on(0.12, 0.42), on(1.02, 0.42), on(1.02, 0.86), on(0.12, 0.86)], "#3a3c44", 0.95);
    v.face([on(0.05, 0.94), on(1.1, 0.94), on(1.02, 1.38), on(0.42, 1.38)], paint, 0.8);
    v.face([on(0.2, 0.97), on(1.02, 0.97), on(0.96, 1.32), on(0.47, 1.32)], "#9db3bd", 1);
  }
}

function van(v: View, fr: Frame, o: Look, p: Place) {
  const paint = o.paint ?? "#eef0ee", turn = -p.d / 0.36;
  for (const w of [-0.82, 0.82]) for (const l of [1.65, -1.55]) v.wheel(fr, l, w, 0.36, 0.22, "#b9bdc4", turn);
  v.loft(fr, [box(-2.4, 2.4, 0.8, 0.1, 0.2), box(-2.5, 2.5, 0.9, 0.2, 0.36)], [DARK]);
  const b = v.loft(fr, [box(-2.58, 2.55, 0.96, 0.14, 0.34), box(-2.6, 2.6, 0.98, 0.16, 1.12)], [paint], paint);
  const c = v.loft(fr, [box(-2.6, 1.95, 0.97, 0.14, 1.1), box(-2.55, 1.1, 0.88, 0.14, 2.3)], [paint], paint);
  c.put(0, 0, 0.08, 0.47, 0.2, 0.66, GLASS); c.put(0, 0, 0.53, 0.92, 0.2, 0.66, GLASS); c.put(0, 0, 0.494, 0.506, 0, 1, "#8b8f94"); b.put(0, 0, 0.494, 0.506, 0.2, 1, "#8b8f94");
  c.put(0, 4, 0.03, 0.97, 0.08, 0.72, GLASS);
  c.put(0, 2, 0.74, 0.96, 0.06, 0.62, GLASS); c.put(0, 6, 0.04, 0.26, 0.06, 0.62, GLASS);
  b.put(0, 2, 0, 1, 0.42, 0.62, o.bag ?? "#3d7ea6"); b.put(0, 6, 0, 1, 0.42, 0.62, o.bag ?? "#3d7ea6");
  b.put(0, 0, 0, 1, 0, 0.16, DARK); b.put(0, 0, 0.34, 0.66, 0.2, 0.34, "#f2c531"); b.put(0, 4, 0.12, 0.88, 0.16, 0.5, DARK);
  lamps(v, b, 0, o, 0.45, 0.98);
  for (const w of [-0.87, 0.87]) for (const l of [1.65, -1.55]) v.disc(fr, l, w, 0.36, 0.23, "#b9bdc4", turn);
}

function bus(v: View, fr: Frame, o: Look, p: Place) {
  const red = o.paint ?? "#c92f2f", turn = -p.d / 0.48;
  for (const w of [-1.1, 1.1]) for (const l of [3.1, -2.6]) v.wheel(fr, l, w, 0.48, 0.3, "#a4a8b0", turn);
  v.loft(fr, [box(-5, 5, 1.05, 0.1, 0.22), box(-5.1, 5.1, 1.15, 0.15, 0.42)], [DARK]);
  const b = v.loft(fr, [box(-5.25, 5.25, 1.25, 0.22, 0.38), box(-5.25, 5.25, 1.26, 0.22, 1.15), box(-5.25, 5.25, 1.26, 0.22, 2.15), box(-5.25, 5.25, 1.26, 0.22, 2.75), box(-5.22, 5.2, 1.25, 0.22, 3.75), box(-5.1, 5.0, 1.12, 0.25, 4.15)], [red], "#e8e2d8");
  for (const [j, n] of [[1, 8], [3, 9]]) for (const i of [2, 6]) for (let k = 0; k < n; k++) b.put(j, i, (k + 0.06) / n, (k + 0.94) / n, 0.08, 0.92, (k + j) % 3 ? GLASS : "#64808f");
  b.put(2, 2, 0, 1, 0.4, 0.6, "#efe6d6"); b.put(2, 6, 0, 1, 0.4, 0.6, "#efe6d6");
  b.put(3, 0, 0.08, 0.92, 0.12, 0.88, GLASS); b.put(3, 0, 0.14, 0.4, 0.2, 0.8, "#7e98a6");
  b.put(1, 0, 0.1, 0.9, 0.1, 0.62, "#8f2023"); for (let k = 0; k < 4; k++) b.put(1, 0, 0.16, 0.84, 0.16 + k * 0.11, 0.2 + k * 0.11, "#5b1518");
  b.put(2, 0, 0.3, 0.7, 0.15, 0.85, "#1f2023"); b.put(2, 0, 0.38, 0.62, 0.35, 0.65, "#ffb52e", true);
  b.put(0, 0, 0.36, 0.64, 0.42, 0.72, "#f2c531");
  b.put(1, 4, 0.04, 0.96, 0, 1, GLASS); b.put(2, 4, 0.12, 0.88, 0.12, 0.9, "#1f2023"); b.put(2, 4, 0.2, 0.8, 0.3, 0.7, "#ffb52e", true); b.put(3, 4, 0.04, 0.96, 0.08, 0.95, GLASS);
  lamps(v, b, 0, o, 0.35, 1);
  for (const w of [-1.13, 1.13]) for (const l of [3.1, -2.6]) v.disc(fr, l, w, 0.48, 0.3, "#a4a8b0", turn);
}

function lorry(v: View, fr: Frame, o: Look, p: Place) {
  const paint = o.paint ?? "#2f6f8f", turn = -p.d / 0.5;
  for (const w of [-1.08, 1.08]) for (const l of [6.6, 2.6, -4.2, -5.5]) v.wheel(fr, l, w, 0.5, 0.34, "#a4a8b0", turn);
  v.loft(fr, [box(-7, 7.6, 0.9, 0.1, 0.5), box(-7, 7.6, 1, 0.1, 1.05)], [DARK]);
  const cab = v.loft(fr, [box(5.5, 7.9, 1.22, 0.2, 0.5), box(5.5, 7.95, 1.24, 0.22, 1.7), box(5.5, 7.6, 1.2, 0.24, 3.1)], [paint], paint);
  cab.put(1, 4, 0.02, 0.98, 0.08, 0.8, GLASS); cab.put(1, 2, 0.45, 0.95, 0.08, 0.75, GLASS); cab.put(1, 6, 0.05, 0.55, 0.08, 0.75, GLASS);
  lamps(v, cab, 0, { ...o, brake: false }, 0.2, 0.5);
  const b = v.loft(fr, [box(-7.2, 5.1, 1.26, 0.06, 1.0), box(-7.2, 5.1, 1.27, 0.06, 4.0)], ["#e9e4d8"], "#f2eee4");
  for (const i of [2, 6]) { b.put(0, i, 0, 1, 0.3, 0.62, paint); b.put(0, i, 0, 1, 0.24, 0.27, "#e0a83a"); }
  b.put(0, 0, 0.05, 0.49, 0.05, 0.94, "#ded8ca"); b.put(0, 0, 0.51, 0.95, 0.05, 0.94, "#ded8ca");
  for (const u of [0.2, 0.36, 0.64, 0.8]) b.put(0, 0, u, u + 0.012, 0.05, 0.94, "#9a968c");
  b.put(0, 0, 0.05, 0.95, 0.42, 0.62, paint);
  const tail = v.loft(fr, [box(-7.3, -7.0, 1.24, 0.2, 0.55), box(-7.3, -7.0, 1.24, 0.2, 1.05)], [DARK]);
  for (let k = 0; k < 4; k++) tail.put(0, 0, 0.12 + k * 0.2, 0.22 + k * 0.2, 0.62, 0.95, k % 2 ? "#d8372f" : "#f0b429");
  tail.put(0, 0, 0.36, 0.64, 0.12, 0.5, "#f2c531");
  lamps(v, tail, 0, o, 0.1, 0.95);
  // the indicator of a lorry sits high as well: on the side marker
  if (o.right && blink(v.t)) v.glow(fr(5.3, 1.3, 1.5), 1, "#ffa21a", 0.7);
}

function tractor(v: View, fr: Frame, o: Look, p: Place) {
  const paint = o.paint ?? "#c23b2e", big = -p.d / 0.86;
  for (const w of [-0.62, 0.62]) v.wheel(fr, 1.45, w, 0.5, 0.3, "#e8c33c", -p.d / 0.5);
  v.loft(fr, [box(-0.9, 2.0, 0.32, 0.08, 0.5), box(-0.9, 2.0, 0.36, 0.08, 1.0)], [DARK]);
  const nose = v.loft(fr, [box(0.35, 2.15, 0.4, 0.12, 0.95), box(0.35, 2.05, 0.36, 0.14, 1.62)], [paint], paint);
  nose.put(0, 4, 0.1, 0.9, 0.1, 0.9, DARK);
  for (const w of [-0.86, 0.86]) v.wheel(fr, -0.55, w, 0.86, 0.46, "#e8c33c", big);
  v.loft(fr, [box(-1.15, 0.4, 0.62, 0.1, 1.0), box(-1.15, 0.4, 0.66, 0.1, 1.45)], [paint], paint);
  const c = v.loft(fr, [box(-1.1, 0.4, 0.66, 0.1, 1.42), box(-1.0, 0.25, 0.62, 0.1, 2.5)], ["#87a3ad"]);
  for (const i of [1, 3, 5, 7]) c.put(0, i, 0, 1, 0, 1, DARK);
  v.stick(fr(-0.4, 0, 1.4), fr(-0.35, 0, 1.85), 0.4, "#35527a"); v.ball(fr(-0.32, 0, 2.12), 0.14, "#d9a581"); // the driver
  v.loft(fr, [box(-1.2, 0.45, 0.74, 0.14, 2.48), box(-1.1, 0.35, 0.66, 0.14, 2.66)], [paint], paint);
  v.stick(fr(-0.9, 0.4, 2.66), fr(-0.9, 0.4, 2.82), 0.12, "#ffa21a", 1, true);
  if ((v.t * 1.7) % 1 < 0.5) v.glow(fr(-0.9, 0.4, 2.82), 0.9, "#ffa21a", 0.7);
  v.stick(fr(-1.16, -0.5, 1.2), fr(-1.16, -0.4, 1.2), 0.16, o.brake ? "#ff2a22" : "#a8262c", 1, !!o.brake); v.stick(fr(-1.16, 0.5, 1.2), fr(-1.16, 0.4, 1.2), 0.16, o.brake ? "#ff2a22" : "#a8262c", 1, !!o.brake);
}

// ---- People and animals: sticks, drawn from the far one to the near one ----
type Part = [P3, () => void];
const lay = (parts: Part[]) => parts.sort((a, b) => b[0][2] - a[0][2]).forEach((p) => p[1]());

/** Where the knee or the elbow is, between two ends in the plane of the walk. */
function joint(ax: number, ay: number, bx: number, by: number, l1: number, l2: number, way: number): [number, number] {
  const dx = bx - ax, dy = by - ay, d = Math.min(Math.hypot(dx, dy), l1 + l2 - 0.001) || 0.01;
  const a = (l1 * l1 - l2 * l2 + d * d) / (2 * d), h = Math.sqrt(Math.max(0, l1 * l1 - a * a));
  return [ax + (dx * a) / d - (dy * h * way) / d, ay + (dy * a) / d + (dx * h * way) / d];
}

function person(v: View, fr: Frame, o: Look, p: Place) {
  const k = (o.tall ?? 1.75) / 1.75, kid = k < 0.8, seed = o.seed ?? 0;
  const fast = p.v > 2.2, stride = (fast ? 2.1 : 1.35) * k, a = (p.d / stride) * Math.PI * 2, amp = clamp(p.v / 0.9, 0, 1) * (fast ? 0.42 : 0.3) * k;
  const top = o.paint ?? "#4f7a5b", legs = o.trousers ?? "#39404f", skin = o.skin ?? "#e3b18c", hair = o.hair ?? "#4a3425";
  const lean = fast ? 0.14 * k : 0, bob = Math.abs(Math.sin(a)) * amp * 0.08;
  const hip = 0.88 * k + bob, neck = 1.42 * k + bob, parts: Part[] = [];
  const add = (l: number, w: number, y: number, draw: () => void) => parts.push([fr(l, w, y), draw]);
  for (const side of [-1, 1]) {
    const ph = a + (side > 0 ? Math.PI : 0), foot = Math.sin(ph) * amp, up = Math.max(0, Math.cos(ph)) * amp * (fast ? 0.7 : 0.32) + 0.05 * k, w = side * 0.1 * k;
    const [kl, ky] = joint(0, hip, foot, up, 0.425 * k, 0.425 * k, 1);
    add(kl, w, ky, () => {
      v.stick(fr(0, w, hip), fr(kl, w, ky), 0.17 * k, legs, side > 0 ? 0.94 : 0.84);
      v.stick(fr(kl, w, ky), fr(foot, w, up), 0.13 * k, legs, side > 0 ? 0.94 : 0.84);
      v.stick(fr(foot - 0.03 * k, w, up - 0.01), fr(foot + 0.13 * k, w, up - 0.01), 0.1 * k, "#2a2728");
    });
    const swing = o.umbrella && side > 0 ? 0 : -Math.sin(ph) * amp * (fast ? 1 : 0.8), aw = side * 0.25 * k, sl = lean + 0.02;
    const raised = side > 0 ? (o.arm ?? 0) : 0;
    let hand: [number, number, number] = [sl + swing, aw * 1.05, (0.86 + Math.abs(swing) * 0.35) * k + bob];
    if (fast) hand = [sl + 0.12 * k + swing, aw * 0.9, (1.06 + swing * 0.4) * k + bob];
    if (o.pram) hand = [0.42 * k, side * 0.2, 1.02 * k];
    if (o.umbrella && side > 0) hand = [0.2, 0.18, 1.2 * k];
    if (raised) hand = [hand[0] + (0.35 - hand[0]) * raised, hand[1] + 0.12 * raised, hand[2] + (1.5 * k - hand[2]) * raised];
    const elbow: [number, number, number] = [(sl + hand[0]) / 2 - 0.05 * k, (aw + hand[1]) / 2 + side * 0.03, (neck - 0.08 * k + hand[2]) / 2 - 0.03 * k];
    add(hand[0], aw * 1.3, 1.1 * k, () => {
      v.stick(fr(sl, aw, neck - 0.08 * k), fr(...elbow), 0.12 * k, top, side > 0 ? 0.9 : 0.8);
      v.stick(fr(...elbow), fr(...hand), 0.1 * k, top, side > 0 ? 0.9 : 0.8);
      v.ball(fr(...hand), 0.055 * k, skin);
    });
  }
  add(0.01, 0, 1.1 * k, () => {
    for (const s of [-1, 1]) v.stick(fr(0, s * 0.08 * k, hip + 0.04 * k), fr(lean, s * 0.13 * k, neck - 0.07 * k), 0.25 * k, top);
    v.stick(fr(0, 0, hip + 0.02), fr(lean, 0, neck - 0.08 * k), 0.26 * k, top);
    if (o.long) v.stick(fr(0, -0.06 * k, hip - 0.2 * k), fr(0, 0.06 * k, hip + 0.1 * k), 0.34 * k, top); // a coat
  });
  if (o.bag) add(-0.2 * k, 0, 1.2 * k, () => { for (const s of [-1, 1]) v.stick(fr(-0.17 * k + lean, s * 0.07 * k, 1.05 * k), fr(-0.17 * k + lean, s * 0.07 * k, 1.32 * k), 0.2 * k, o.bag!); });
  const hr = (kid ? 0.155 : 0.12) * (kid ? 1 : k), hy = neck + hr * 1.35, yaw = o.turn ?? 0, hl = lean * 1.3, dx = Math.cos(yaw), dw = Math.sin(yaw);
  add(hl, 0, neck, () => v.stick(fr(lean, 0, neck - 0.05), fr(hl, 0, hy), 0.1 * k, skin, 0.88));
  parts.push([fr(hl, 0, hy), () => {
    const back = fr(hl - dx * hr * 0.3, -dw * hr * 0.3, hy + hr * 0.18), face = fr(hl + dx * hr * 0.14, dw * hr * 0.14, hy - hr * 0.06);
    const draw: Part[] = [[back, () => { v.ball(back, hr * 1.06, hair); if (seed % 2 > 0.99) v.stick(back, fr(hl - dx * hr * 0.5, -dw * hr * 0.5, hy - hr * 1.3), hr * 1.5, hair); }], [face, () => v.ball(face, hr * 0.93, skin)]];
    lay(draw);
    if (o.helmet) v.ball(fr(hl, 0, hy + hr * 0.5), hr * 0.95, o.helmet);
  }]);
  if (o.umbrella) parts.push([fr(0.2, 0.15, 2), () => {
    v.stick(fr(0.18, 0.16, 1.2 * k), fr(0.12, 0.08, 2.15 * k), 0.03, "#3a3a40");
    const N = 12, rim = Array.from({ length: N }, (_, i) => fr(0.12 + Math.cos((i / N) * 6.283) * 0.58, 0.08 + Math.sin((i / N) * 6.283) * 0.58, 1.86 * k)), tip = fr(0.12, 0.08, 2.18 * k);
    for (let i = 0; i < N; i++) v.face([rim[i], rim[(i + 1) % N], tip], o.umbrella!, i % 2 ? 1.02 : 0.88);
  }]);
  if (o.pram) parts.push([fr(0.8, 0, 0.5), () => {
    for (const w of [-0.24, 0.24]) for (const l of [0.6, 1.15]) v.ball(fr(l, w, 0.12), 0.12, DARK);
    for (const w of [-0.24, 0.24]) v.stick(fr(0.42, w, 1.02), fr(1.1, w, 0.22), 0.04, "#6b6f78");
    v.loft(fr, [box(0.55, 1.15, 0.2, 0.08, 0.38), box(0.5, 1.25, 0.25, 0.1, 0.75)], ["#3f6a86"], "#e9dfcf");
    v.loft(fr, [box(0.88, 1.25, 0.25, 0.1, 0.75), box(0.95, 1.15, 0.2, 0.1, 1.02)], ["#335a74"], "#335a74");
  }]);
  if (o.dog) parts.push([fr(1.1, 0.35, 0.3), () => {
    const st = (l: number, ph: number) => l + Math.sin(a * 1.8 + ph) * clamp(p.v, 0, 1) * 0.1, dog = "#a9713f";
    for (const [l, w, ph] of [[0.85, 0.28, 0], [0.85, 0.42, 3], [1.25, 0.28, 3], [1.25, 0.42, 0]]) v.stick(fr(l, w, 0.36), fr(st(l, ph), w, 0.04), 0.07, dog, 0.82);
    v.stick(fr(0.85, 0.35, 0.42), fr(1.27, 0.35, 0.44), 0.21, dog); v.stick(fr(1.3, 0.35, 0.48), fr(1.44, 0.35, 0.62), 0.15, dog); v.stick(fr(1.46, 0.35, 0.63), fr(1.58, 0.35, 0.6), 0.12, dog);
    v.stick(fr(0.78, 0.35, 0.47), fr(0.66, 0.35 + Math.sin(v.t * 9) * 0.06, 0.62), 0.05, dog); v.stick(fr(1.3, 0.35, 0.5), fr(0.2, 0.26, 0.9 * k), 0.015, "#6b2f2f");
  }]);
  lay(parts);
}

function cyclist(v: View, fr0: Frame, o: Look, p: Place) {
  const top = o.paint ?? "#e0a22e", legs = o.trousers ?? "#2f3542", skin = o.skin ?? "#e3b18c", a = p.d / 0.95, tilt = Math.sin(a) * 0.015;
  const fr: Frame = (l, w, y) => fr0(l, w + y * tilt, y);
  const parts: Part[] = [];
  const tyre = (l: number) => { const N = 18, q = Array.from({ length: N }, (_, i) => fr(l + Math.cos((i / N) * 6.283) * 0.34, 0, 0.35 + Math.sin((i / N) * 6.283) * 0.34)); if (q.some((x) => x[2] < 0.6)) return; for (let i = 0; i < N; i++) v.stick(q[i], q[(i + 1) % N], 0.05, "#26272b"); for (let i = 0; i < 3; i++) v.stick(q[i * 3], q[i * 3 + 9], 0.012, "#8d9098"); };
  parts.push([fr(0, 0, 0.4), () => {
    tyre(-0.52); tyre(0.52);
    const bar = "#2c7a86";
    for (const [x, y] of [[[-0.52, 0.35], [-0.2, 0.85]], [[-0.52, 0.35], [-0.03, 0.3]], [[-0.03, 0.3], [-0.2, 0.92]], [[-0.18, 0.82], [0.38, 0.88]], [[-0.03, 0.3], [0.4, 0.8]], [[0.36, 0.98], [0.52, 0.35]]]) v.stick(fr(x[0], 0, x[1]), fr(y[0], 0, y[1]), 0.045, bar);
    v.stick(fr(0.4, -0.24, 1.02), fr(0.4, 0.24, 1.02), 0.04, DARK); v.stick(fr(-0.3, 0, 0.95), fr(-0.1, 0, 0.96), 0.1, DARK);
    v.stick(fr(-0.32, 0, 0.78), fr(-0.33, 0, 0.8), 0.08, "#ff3a30", 1, true); v.glow(fr(-0.34, 0, 0.8), 0.35, "#ff3020", (v.t * 2) % 1 < 0.5 ? 0.8 : 0.2);
  }]);
  for (const side of [-1, 1]) {
    const ph = a + (side > 0 ? 0 : Math.PI), fl = -0.03 + Math.cos(ph) * 0.17, fy = 0.32 - Math.sin(ph) * 0.17, [kl, ky] = joint(-0.18, 0.98, fl, fy, 0.44, 0.44, 1), w = side * 0.1;
    parts.push([fr(kl, w * 1.6, ky), () => { v.stick(fr(-0.18, w, 0.98), fr(kl, w * 1.2, ky), 0.17, legs, side > 0 ? 0.95 : 0.84); v.stick(fr(kl, w * 1.2, ky), fr(fl, w, fy + 0.04), 0.12, side > 0 ? skin : skin, side > 0 ? 0.95 : 0.84); v.stick(fr(fl - 0.05, w, fy), fr(fl + 0.12, w, fy), 0.09, "#f0f0ea"); }]);
    const out = side > 0 ? (o.arm ?? 0) : 0, sh: [number, number, number] = [0.17, side * 0.2, 1.43], hand: [number, number, number] = [0.4 - 0.28 * out, side * 0.24 + 0.62 * out, 1.05 + 0.36 * out];
    const el: [number, number, number] = [0.29 - 0.13 * out, side * 0.3 + 0.24 * out, 1.18 + 0.23 * out];
    parts.push([fr(0.3, side * 0.3, 1.2), () => { v.stick(fr(...sh), fr(...el), 0.13, top, side > 0 ? 0.94 : 0.82); v.stick(fr(...el), fr(...hand), 0.1, top, side > 0 ? 0.94 : 0.82); v.ball(fr(...hand), 0.065, skin); }]);
  }
  parts.push([fr(-0.05, 0, 1.2), () => { for (const s of [-1, 1]) v.stick(fr(-0.17, s * 0.07, 1.02), fr(0.14, s * 0.12, 1.4), 0.25, top); }]);
  if (o.bag) parts.push([fr(-0.22, 0, 1.3), () => { for (const s of [-1, 1]) v.stick(fr(-0.24, s * 0.06, 1.14), fr(-0.06, s * 0.06, 1.42), 0.2, o.bag!); }]);
  const yaw = o.turn ?? 0, hl = 0.27, dx = Math.cos(yaw), dw = Math.sin(yaw);
  parts.push([fr(hl, 0, 1.6), () => { const f = fr(hl + dx * 0.04, dw * 0.04, 1.62), b = fr(hl - dx * 0.04, -dw * 0.04, 1.63); v.stick(fr(0.18, 0, 1.45), fr(hl, 0, 1.6), 0.1, skin, 0.88); lay([[f, () => v.ball(f, 0.115, skin)], [b, () => v.ball(b, 0.118, o.hair ?? "#3b2b20")]]); v.stick(fr(hl - dx * 0.07, -dw * 0.07, 1.7), fr(hl + dx * 0.05, dw * 0.05, 1.71), 0.2, o.helmet ?? "#f3f1ea"); }]);
  lay(parts);
}

function horse(v: View, fr: Frame, o: Look, p: Place) {
  const coat = o.paint ?? "#7a4a2c", mane = "#2e2019", a = (p.d / 1.7) * Math.PI * 2, amp = clamp(p.v, 0, 1) * 0.26, nod = Math.sin(a) * 0.04, parts: Part[] = [];
  for (const [l, w, ph] of [[-0.62, -0.17, 0], [-0.62, 0.17, 3.14], [0.62, -0.15, 1.57], [0.62, 0.15, 4.71]]) {
    const foot = l + Math.sin(a + ph) * amp, up = Math.max(0, Math.cos(a + ph)) * 0.12 * clamp(p.v, 0, 1), [kl, ky] = joint(l, 1.05, foot, up + 0.1, 0.52, 0.5, l < 0 ? -1 : 1);
    parts.push([fr(l, w * 1.3, 0.5), () => { v.stick(fr(l, w, 1.15), fr(kl, w, ky), 0.21, coat, w > 0 ? 0.92 : 0.8); v.stick(fr(kl, w, ky), fr(foot, w, up + 0.1), 0.11, coat, w > 0 ? 0.86 : 0.75); v.stick(fr(foot, w, up + 0.16), fr(foot, w, up + 0.05), 0.13, "#efe6d6"); }]);
  }
  parts.push([fr(0, 0, 1.25), () => {
    const order: Part[] = [[fr(-0.6, 0, 1.3), () => v.stick(fr(-0.55, -0.05, 1.3), fr(-0.55, 0.05, 1.3), 0.66, coat)], [fr(0, 0, 1.3), () => v.stick(fr(-0.5, 0, 1.28), fr(0.55, 0, 1.28), 0.62, coat, 0.97)], [fr(0.6, 0, 1.3), () => v.stick(fr(0.55, 0, 1.3), fr(0.6, 0, 1.36), 0.56, coat, 0.94)]];
    lay(order);
    v.stick(fr(-0.15, -0.26, 1.5), fr(-0.15, 0.26, 1.5), 0.22, "#2f3a4a"); // the saddle
  }]);
  parts.push([fr(1, 0, 1.8), () => {
    v.stick(fr(0.62, 0, 1.45), fr(1.02, 0, 1.95 + nod), 0.34, coat, 0.95); v.stick(fr(0.55, 0, 1.68), fr(0.93, 0, 2.08 + nod), 0.13, mane);
    v.stick(fr(1.04, 0, 2.0 + nod), fr(1.42, 0, 1.72 + nod), 0.21, coat); for (const w of [-0.08, 0.08]) v.stick(fr(1.0, w, 2.06 + nod), fr(1.0, w * 1.3, 2.22 + nod), 0.07, coat);
  }]);
  const sway = Math.sin(a) * 0.08;
  parts.push([fr(-0.95, 0, 1), () => { v.stick(fr(-0.86, 0, 1.42), fr(-0.97, sway * 0.4, 1.1), 0.15, mane); v.stick(fr(-0.97, sway * 0.4, 1.1), fr(-0.95, sway, 0.62), 0.2, mane); }]);
  // the rider, in a bright vest
  const vest = "#d7ee3b";
  for (const side of [-1, 1]) parts.push([fr(0, side * 0.42, 1.2), () => { v.stick(fr(-0.12, side * 0.16, 1.64), fr(0.18, side * 0.36, 1.3), 0.17, "#e9e2d2", side > 0 ? 1 : 0.88); v.stick(fr(0.18, side * 0.36, 1.3), fr(0.02, side * 0.38, 0.88), 0.13, "#26262b"); v.stick(fr(-0.08, side * 0.2, 2.1), fr(0.08, side * 0.3, 1.86), 0.12, "#3a4a66"); v.stick(fr(0.08, side * 0.3, 1.86), fr(0.35, side * 0.1, 1.82), 0.09, "#3a4a66"); }]);
  parts.push([fr(-0.1, 0, 1.9), () => { for (const s of [-1, 1]) v.stick(fr(-0.13, s * 0.07, 1.7), fr(-0.1, s * 0.12, 2.08), 0.25, vest); v.stick(fr(-0.24, -0.15, 1.86), fr(-0.24, 0.15, 1.86), 0.05, "#c9ced2"); }]);
  parts.push([fr(-0.08, 0, 2.3), () => { v.stick(fr(-0.1, 0, 2.15), fr(-0.07, 0, 2.28), 0.1, "#e3b18c", 0.9); v.ball(fr(-0.05, 0, 2.33), 0.115, "#e3b18c"); v.ball(fr(-0.08, 0, 2.39), 0.13, "#23242a"); }]);
  lay(parts);
}

function ball(v: View, fr: Frame, o: Look, p: Place) {
  const up = Math.abs(Math.sin(p.d * 1.5)) * 0.32 * Math.exp(-p.d / 7) + 0.15;
  v.ball(fr(0, 0, up), 0.15, o.paint ?? "#e8452e"); v.ball(fr(0, -0.04, up + 0.05), 0.07, "#ffd9c2");
}

export type Kind = "car" | "van" | "bus" | "lorry" | "tractor" | "person" | "cyclist" | "horse" | "ball";
export const MOVERS: Record<Kind, (v: View, fr: Frame, o: Look, p: Place) => void> = { car, van, bus, lorry, tractor, person, cyclist, horse, ball };
/** Half its length, half its width, its height, and the room between its axles. */
export const SIZE: Record<Kind, [number, number, number, number]> = {
  car: [2.08, 0.89, 1.45, 2.56], van: [2.6, 0.98, 2.3, 3.2], bus: [5.25, 1.26, 4.15, 5.7], lorry: [7.6, 1.27, 4, 8], tractor: [2.1, 1.1, 2.8, 2],
  person: [0.25, 0.28, 1.8, 0.5], cyclist: [0.9, 0.3, 1.8, 1.04], horse: [1.3, 0.4, 2.45, 1.3], ball: [0.15, 0.15, 0.3, 0.1],
};

