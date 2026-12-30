// The evening page, without Svelte or Tauri, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { plus, ymd } from "../plan-logic.ts";

/** What was said or typed, one thought a line. Spoken words come as one long line: that is cut at its sentences. */
export const thoughts = (body: string) => body.split("\n").flatMap((l) => (l.length > 70 ? l.split(/(?<=[.!?])\s+(?=\S)/) : [l]))
  .map((l) => l.replace(/^\s*(?:[-*•]|\d+[.)])\s+/, "").trim()).filter((l) => /[\p{L}\p{N}]/u.test(l));

/** After midnight "tomorrow" is the day that comes when the user wakes up. */
export const nextDay = (now: Date) => (now.getHours() < 5 ? ymd(now) : plus(ymd(now), 1));

/** The times to choose from: every half hour from 19:00 to 1:30, and never. */
export const TIMES = [...Array.from({ length: 14 }, (_, i) => { const m = (19 * 60 + i * 30) % 1440; return `${String(Math.floor(m / 60)).padStart(2, "0")}:${m % 60 ? "30" : "00"}`; }), ""];

/** The line that the second read has and the first one had not, or had once less. "" when there is none. */
export const grown = (was: { raw: string }[], now: { raw: string }[]) => { const left = was.map((t) => t.raw); return now.find((t) => { const i = left.indexOf(t.raw); if (i >= 0) left.splice(i, 1); return i < 0; })?.raw ?? ""; };
