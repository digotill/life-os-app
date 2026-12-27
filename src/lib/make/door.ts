// The door of the locked frame: what may come out of a tool, and nothing else. A tool is a page that nobody has read, so each
// message is held against its form here before anything is done with it. The other half is src-tauri/src/make/frame/first.js.

/** What a tool may keep, in bytes. Rust holds it against the same number (make/files.rs). */
export const MOST = 1024 * 1024;
/** Messages a tool may send in one second. A tool that keeps something at every key stays far below. */
export const RATE = 200;

/** What was looked at, and only this list: a tool cannot put words of its own under "looked at". */
export const POINTS = ["opens", "empty", "press", "filled", "fits", "read", "keys"] as const;
export type Point = { id: (typeof POINTS)[number]; n: number };
export const says = ({ id, n }: Point) => ({
  opens: "It opens without an error.",
  empty: "An empty field gives no error.",
  press: n === 1 ? "Its button was pressed and gave no error." : `${n} buttons were pressed, none gave an error.`,
  filled: "Filled fields give no error.",
  fits: "It fits a narrow window, 360 px wide.",
  read: "Its words can be read in light and dark.",
  keys: "The keyboard reaches all that can be pressed.",
})[id];

export type Word =
  | { tool: "ready" }
  | { tool: "pong"; n: number }
  | { tool: "keep"; id: number; text: string }
  | { tool: "kept"; id: number }
  | { tool: "wrong"; text: string; line: number }
  | { tool: "step"; step: string; other: boolean }
  | { tool: "looked"; points: Point[]; bad: string[] };

const whole = (n: unknown): n is number => typeof n === "number" && Number.isSafeInteger(n) && n >= 0;
const line = (t: unknown, most: number): t is string => typeof t === "string" && t.length <= most;
/** An object with exactly these names, plus those of `may`. */
const only = (d: Record<string, unknown>, must: string[], may: string[] = []) => must.every((k) => k in d) && Object.keys(d).every((k) => k === "tool" || must.includes(k) || may.includes(k));

/** Bytes of a text, without making them for one that is too long anyway. */
export const size = (t: string) => (t.length > MOST ? t.length : new TextEncoder().encode(t).length);

/** One message of a tool, or null for all that does not have the form. */
export function word(data: unknown): Word | null {
  if (typeof data !== "object" || data === null || Object.getPrototypeOf(data) !== Object.prototype) return null;
  const d = data as Record<string, unknown>;
  switch (d.tool) {
    case "ready": return only(d, []) ? { tool: "ready" } : null;
    case "pong": return only(d, ["n"]) && whole(d.n) ? { tool: "pong", n: d.n } : null;
    case "keep": return only(d, ["id", "text"]) && whole(d.id) && typeof d.text === "string" ? { tool: "keep", id: d.id, text: d.text } : null;
    case "kept": return only(d, ["id"]) && whole(d.id) ? { tool: "kept", id: d.id } : null;
    case "wrong": return only(d, ["text", "line"]) && line(d.text, 300) && whole(d.line) ? { tool: "wrong", text: d.text, line: d.line } : null;
    case "look": {
      if (d.done === true) {
        if (!only(d, ["done", "points", "bad"]) || !Array.isArray(d.points) || !Array.isArray(d.bad) || d.points.length > POINTS.length || d.bad.length > 8 || !d.bad.every((b) => line(b, 600))) return null;
        const points = d.points.filter((p): p is Point => POINTS.includes(p?.id) && whole(p?.n));
        return points.length === d.points.length ? { tool: "looked", points: points.map(({ id, n }) => ({ id, n })), bad: [...d.bad] } : null;
      }
      return only(d, ["step"], ["other"]) && line(d.step, 120) ? { tool: "step", step: d.step, other: d.other === true } : null;
    }
    default: return null;
  }
}

/** Two to four points for the owner, those that say most first. */
export const best = (points: Point[]) => POINTS.flatMap((id) => points.filter((p) => p.id === id).slice(0, 1)).slice(0, 4);

/** Counts messages: true once there were more than `RATE` in one second. */
export function flood(now: () => number = () => performance.now()) {
  let from = -Infinity, n = 0;
  return () => { const t = now(); if (t - from >= 1000) [from, n] = [t, 0]; return ++n > RATE; };
}
