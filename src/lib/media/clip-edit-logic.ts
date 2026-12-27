// The numbers behind a shorter or smaller clip, and what a post on YouTube may say. No Tauri or $lib imports, so `npm test` runs it.
import type { Frame } from "./crop-logic";

export type Shape = "all" | "wide" | "square" | "tall" | "own";
const RATIO = { wide: 16 / 9, square: 1, tall: 9 / 16 } as const;
export const LEAST = 0.5; // seconds, as in clipedit.rs

/** The largest frame of a shape in the middle of a picture of `w` x `h`. */
export function frameOf(shape: Shape, w: number, h: number): Frame {
  if (shape === "all" || shape === "own" || !w || !h) return { x: 0, y: 0, w: 1, h: 1 };
  const k = (RATIO[shape] * h) / w, fw = Math.min(1, k), fh = Math.min(1, 1 / k);
  return { x: (1 - fw) / 2, y: (1 - fh) / 2, w: fw, h: fh };
}
/** The shapes a picture can still get: not the one it has. */
export const shapesFor = (w: number, h: number): Shape[] => ["all", ...(["wide", "square", "tall"] as const).filter((s) => Math.abs(RATIO[s] / (w / h) - 1) > 0.02)];

/** The sizes below the one it has, by its short side in pixels. 0 is as it is. */
export const sizesFor = (short: number) => [0, ...[1440, 1080, 720, 480].filter((s) => s < short - 1)];

export type Span = { from: number; to: number };
/** One end moved to `at`: never past the other one, nor out of the clip. */
export function pullEnd(s: Span, end: "from" | "to", at: number, long: number): Span {
  const least = Math.min(LEAST, long);
  return end === "from" ? { from: Math.max(0, Math.min(at, s.to - least)), to: s.to } : { from: s.from, to: Math.min(long, Math.max(at, s.from + least)) };
}
/** `1:04.5`: with the tenth, as a cut needs it. */
export function tenths(s: number) {
  const t = Math.round(Math.max(0, s) * 10), m = Math.floor(t / 600);
  return `${m}:${String(Math.floor(t / 10) % 60).padStart(2, "0")}.${t % 10}`;
}

/** The name to start with: the one of the clip, without the mark of an edit and what YouTube does not take. */
export const titleFor = (name: string) => [...name.replace(/ \(edited\)(?: \(\d+\))?$/, "").replace(/[<>]/g, "").trim()].slice(0, 100).join("");
/** What YouTube would refuse, in words. "" when it is fine. The same rules are in ytpost.rs. */
export function postWrong(title: string, about: string) {
  if (!title.trim()) return "Give the video a name.";
  if ([...title.trim()].length > 100) return "The name can have 100 letters at most.";
  if ([...about.trim()].length > 5000) return "The description can have 5,000 letters at most.";
  return /[<>]/.test(title + about) ? "YouTube does not take < or >." : "";
}
