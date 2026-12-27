// The motion of a folder that opens into its clips and folds back. Every part of it follows one number: 0 is the folder, 1 the
// opened page. A spring moves that number, so a turn halfway goes on from where it is and with the speed it has. The frames are
// worked out before it starts and handed to the browser, so it keeps running while the clips are built.
// No Tauri or $lib imports, so `npm test` runs it.

export type Rect = { left: number; top: number; width: number; height: number };
/** Where the number is `ms` after the start, and its speed per ms. */
export type Spring = { to: number; ms: number; at: (ms: number) => { x: number; v: number } };

const DONE = 0.002; // closer than this to its end it stands: under a pixel for the picture
/** From `x` with speed `v` to `to`, never past it and back. It opens in about 350 ms and folds a little faster; a smaller `w` is slower. */
export function spring(x: number, v: number, to: number, w = to > 0 ? 0.0235 : 0.027): Spring {
  const a = x - to, b = v + w * a;
  const at = (ms: number) => { const e = Math.exp(-w * ms); return { x: to + (a + b * ms) * e, v: (b - w * (a + b * ms)) * e }; };
  let ms = 0;
  while (ms < 600 && (Math.abs(at(ms).x - to) > DONE || Math.abs(at(ms).v) > DONE / 16)) ms += 16;
  return { to, ms: Math.max(ms, 16), at };
}
/** The frames of one part, evenly spread: `look` says how it is at each number. The last one is the end, to the letter. */
export const frames = (s: Spring, look: (x: number) => Keyframe): Keyframe[] => {
  const n = Math.max(1, Math.round(s.ms / 16));
  return Array.from({ length: n + 1 }, (_, i) => look(i === n ? s.to : s.at((i * s.ms) / n).x));
};

const mix = (a: number, b: number, x: number) => a + (b - a) * x;
/** The part of the way from `a` to `b` that `x` has gone, 0 to 1. */
export const part = (x: number, a: number, b: number) => Math.min(1, Math.max(0, (x - a) / (b - a)));
/** The transform of a thing that lies over `from` at 0 and rests at `own`, or `lift` px under it. Its corner is the origin. */
export function between(from: Rect, own: Rect, x: number, lift = 0): string {
  const w = mix(from.width / own.width, 1, x), h = mix(from.height / own.height, 1, x);
  return `translate(${mix(from.left - own.left, 0, x).toFixed(2)}px, ${mix(from.top - own.top, lift, x).toFixed(2)}px) scale(${w.toFixed(4)}, ${h.toFixed(4)})`;
}
/** The round corners on the way: `a` px at `from`, `b` px at `own`, as the clip of a thing that `between` stretches. */
export function corners(from: Rect, own: Rect, a: number, b: number, x: number): string {
  const r = mix(a, b, x), w = mix(from.width / own.width, 1, x), h = mix(from.height / own.height, 1, x);
  return `inset(0px round ${(r / w).toFixed(2)}px / ${(r / h).toFixed(2)}px)`;
}
/** How far the page must be scrolled so that a box stands in view: `now` when it does, else with the box in the middle. */
export const scrollFor = (box: Rect, now: number, top: number, bottom: number) =>
  box.top >= top && box.top + box.height <= bottom ? now : Math.max(0, now + box.top - (top + bottom - box.height) / 2);

/** What moves now: the spring, and the animations that follow it. */
export type Way = { spring: Spring; runs: Animation[] };
/** Plays the parts of a folder along its spring. Each part says how it looks at a number. */
export const run = (parts: [HTMLElement, (x: number) => Keyframe][], s: Spring) => parts.map(([el, look]) => el.animate(frames(s, look), { duration: s.ms, fill: "both" }));
/** Where it is now, and how fast. */
export const now = (w: Way) => w.spring.at(Math.min(w.spring.ms, Number(w.runs[0]?.currentTime ?? 0)));

// ---- A picture that flies out of its tile and back into it (fly.ts) ----

/** A picture under way, in the window: the box all of it takes, the part of that which shows, how round its corners are and how it is turned. */
export type Pose = { box: Rect; cut: Rect; r: number; turn: number };
/** Where a picture of this shape (width / height) stands in a room: all of it inside, or, with `cover`, so large that it fills the room. */
export function fit(room: Rect, shape: number, cover = false): Rect {
  const wide = room.width / room.height > shape, byHeight = wide !== cover;
  const width = byHeight ? room.height * shape : room.width, height = byHeight ? room.height : room.width / shape;
  return { left: room.left + (room.width - width) / 2, top: room.top + (room.height - height) / 2, width, height };
}
export const mixBox = (a: Rect, b: Rect, x: number): Rect => ({ left: mix(a.left, b.left, x), top: mix(a.top, b.top, x), width: Math.max(1, mix(a.width, b.width, x)), height: Math.max(1, mix(a.height, b.height, x)) });
/** Where a way must start so that it is at `at` when `x` of it is gone, and ends at `end`: a card under way turns, and its end has moved. */
export function through(at: Rect, end: Rect, x: number): Rect {
  const k = Math.max(0.02, 1 - x), one = (a: number, b: number) => (a - x * b) / k;
  return { left: one(at.left, end.left), top: one(at.top, end.top), width: one(at.width, end.width), height: one(at.height, end.height) };
}
/** Between two of them. Under 0 it is still on its old way: a turn does not stop it dead. */
export const mixPose = (a: Pose, b: Pose, x: number): Pose => ({ box: mixBox(a.box, b.box, x), cut: mixBox(a.cut, b.cut, x), r: Math.max(0, mix(a.r, b.r, x)), turn: mix(a.turn, b.turn, x) });
/** How a part that rests at `own` is drawn so that the picture in it lies as `p` says. `pic`: where the picture rests, in the middle of `own`.
    Both are drawn from their middle, the browser's own origin. */
export function drawn(p: Pose, own: Rect, pic: Rect = own): { transform: string; clipPath: string } {
  const s = p.box.width / pic.width, mid = (a: Rect) => [a.left + a.width / 2, a.top + a.height / 2], [x, y] = mid(p.box), [ox, oy] = mid(own);
  const left = x - (own.width / 2) * s, top = y - (own.height / 2) * s;
  const px = (n: number) => `${(n / s).toFixed(2)}px`;
  const { cut } = p;
  return {
    transform: `translate(${(x - ox).toFixed(2)}px, ${(y - oy).toFixed(2)}px) rotate(${p.turn.toFixed(3)}deg) scale(${s.toFixed(5)})`,
    clipPath: `inset(${px(cut.top - top)} ${px(left + own.width * s - cut.left - cut.width)} ${px(top + own.height * s - cut.top - cut.height)} ${px(cut.left - left)} round ${px(p.r)})`,
  };
}
/** It went from `a` to `b` with speed `v` and stands at `at`. Its speed on the new way from there to `to`: under 0 when that leads back. */
export function speedOn(a: Rect, b: Rect, v: number, at: Rect, to: Rect): number {
  const keys = ["left", "top", "width", "height"] as const, way = keys.map((k) => to[k] - at[k]), long = way.reduce((sum, d) => sum + d * d, 0);
  return long < 1 ? 0 : keys.reduce((sum, k, i) => sum + (b[k] - a[k]) * v * way[i], 0) / long;
}
