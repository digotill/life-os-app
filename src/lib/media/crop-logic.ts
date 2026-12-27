// The numbers behind cropping and turning a photo. No Tauri or $lib imports, so `npm test` runs it.
// A frame is a part of the picture as it stands on the screen, turned already: 0 to 1 from the left and the top.

export type Frame = { x: number; y: number; w: number; h: number };
export const WHOLE: Frame = { x: 0, y: 0, w: 1, h: 1 };
/** What a finger or the mouse holds: letters of the sides that move, or "" for the whole frame. */
export type Grip = "" | "n" | "e" | "s" | "w" | "ne" | "nw" | "se" | "sw";

const keep = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

/** The frame after a pull of dx, dy from where it was when the pull began. It stays inside the picture and never gets smaller than `least`. */
export function pull(f: Frame, grip: Grip, dx: number, dy: number, least: { w: number; h: number }): Frame {
  if (!grip) return { ...f, x: keep(f.x + dx, 0, 1 - f.w), y: keep(f.y + dy, 0, 1 - f.h) };
  const lw = Math.min(least.w, f.w), lh = Math.min(least.h, f.h); // a frame that is smaller already does not jump
  let { x, y, w, h } = f;
  if (grip.includes("w")) { x = keep(f.x + dx, 0, f.x + f.w - lw); w = f.x + f.w - x; }
  if (grip.includes("e")) w = keep(f.w + dx, lw, 1 - f.x);
  if (grip.includes("n")) { y = keep(f.y + dy, 0, f.y + f.h - lh); h = f.y + f.h - y; }
  if (grip.includes("s")) h = keep(f.h + dy, lh, 1 - f.y);
  return { x, y, w, h };
}

/** The same part of the picture after a quarter turn to the right. */
export const turnRight = (f: Frame): Frame => ({ x: 1 - f.y - f.h, y: f.x, w: f.h, h: f.w });
export const turnLeft = (f: Frame): Frame => ({ x: f.y, y: 1 - f.x - f.w, w: f.h, h: f.w });

/** What is drawn: the size of the new picture in whole pixels, and where the corner of the frame stands in the turned picture. */
export function cutOf(width: number, height: number, turn: number, f: Frame) {
  const [W, H] = turn % 2 ? [height, width] : [width, height];
  const x = Math.round(f.x * W), y = Math.round(f.y * H);
  return { x, y, w: Math.max(1, Math.min(W - x, Math.round(f.w * W))), h: Math.max(1, Math.min(H - y, Math.round(f.h * H))) };
}

/** Whether saving would make the same picture again. */
export const same = (turn: number, f: Frame) => turn % 4 === 0 && f.x < 0.002 && f.y < 0.002 && f.w > 0.998 && f.h > 0.998;
