// A to-do with a place in the day: "Write the essay 15:00-15:45". The time stands at the end of its line, so the line can still be
// ticked, and the reminder still comes before its start (remind.rs, `time_at_end`).

export type TodoTime = { name: string; s: number; e: number };
/** What a to-do takes when the user pulls it into the day, and when its line has only a start. */
export const TODO_LEN = 30;

const END = /^(.*\S)\s+(\d{1,2}):(\d\d)(?:\s*[-–]\s*(\d{1,2}):(\d\d))?\s*$/;

/** The name and the minutes of a to-do that ends in a time, else null. An end at or before the start is no length. */
export function todoTime(text: string): TodoTime | null {
  const m = END.exec(text);
  if (!m || +m[2] > 23 || +m[3] > 59) return null;
  const s = +m[2] * 60 + +m[3];
  const e = m[4] !== undefined ? +m[4] * 60 + +m[5] : -1;
  if (m[4] !== undefined && (+m[5] > 59 || e > 1440)) return null;
  return { name: m[1], s, e: e > s ? e : Math.min(1440, s + TODO_LEN) };
}

const two = (n: number) => String(n).padStart(2, "0");
const at = (min: number) => `${two(Math.floor(min / 60))}:${two(min % 60)}`;

/** The line's text with this time; with no start the time goes and the words stay. */
export function withTime(text: string, s: number | null, e = 0): string {
  const name = todoTime(text)?.name ?? text.trim();
  return s === null ? name : `${name} ${at(s)}-${at(Math.min(1440, Math.max(e, s + 5)))}`;
}
