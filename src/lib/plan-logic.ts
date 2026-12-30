// Pure date maths for the Habits, To-do, Focus and Year pages. No Tauri or $lib imports, so `npm test` runs it.
// Dates are local YYYY-MM-DD strings, compared as strings.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtDate } from "./fmt.ts";

export type Bucket = "rolled" | "today" | "week" | "later" | "someday" | "done";

/** YYYY-MM-DD in local time. */
export const ymd = (d: Date) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;

/** Local midnight of a YYYY-MM-DD string. */
export const parse = (s: string) => {
  const [y, m, d] = s.split("-").map(Number);
  return new Date(y, m - 1, d);
};

/** The date `n` days after `s`. Date arithmetic on the calendar, so clock changes do not shift it. */
export const plus = (s: string, n: number) => {
  const d = parse(s);
  d.setDate(d.getDate() + n);
  return ymd(d);
};

/** Whole days from `a` to `b`. */
export const between = (a: string, b: string) => Math.round((parse(b).getTime() - parse(a).getTime()) / 864e5);

/** The Monday of the week holding `s`. */
export const monday = (s: string) => plus(s, -((parse(s).getDay() + 6) % 7));

export type Ticks = Record<string, string[]>;
const has = (ticks: Ticks, day: string, name: string) => (ticks[day] ?? []).some((n) => n.toLowerCase() === name.toLowerCase());

const HALF = 13; // days: so many ticks in a row make 50, and so many missed days take half away
const KEEP = 0.5 ** (1 / HALF);
const dayNo = (day: string) => Date.parse(day) / 864e5; // midnight UTC, so each day is one whole number
const SPARE = 2; // in each week, Monday to Sunday
/** The days of a habit that were missed and are paid for: the first two of each week since its first tick. Five days make a full week.
    Today is not missed yet, and a low day costs none. */
export function spares(ticks: Ticks, name: string, today: string, low: Record<string, unknown> = {}): Set<string> {
  const on = new Set(Object.keys(ticks).filter((d) => d <= today && has(ticks, d, name)).map(dayNo)), out = new Set<string>();
  let left = SPARE;
  for (let d = Math.min(...on); d < dayNo(today); d++) {
    if ((d + 3) % 7 === 0) left = SPARE; // day 0 was a Thursday
    if (!left || on.has(d)) continue;
    const day = new Date(d * 864e5).toISOString().slice(0, 10);
    if (!(day in low)) { out.add(day); left--; }
  }
  return out;
}

/** How strong a habit is, 0 to 100, for each day from its first tick to today. A tick adds a little, a missed day takes a little
    off, never all of it. Today is not missed yet, and a low day or a spare day waits: it takes nothing off. */
export function strengths(ticks: Ticks, name: string, today: string, low: Record<string, unknown> = {}): number[] {
  const on = new Set(Object.keys(ticks).filter((d) => d <= today && has(ticks, d, name)).map(dayNo)), waits = new Set([...Object.keys(low), ...spares(ticks, name, today, low)].map(dayNo));
  const out: number[] = [], end = dayNo(today);
  let s = 0;
  for (let d = Math.min(...on); d <= end; d++) {
    if (on.has(d)) s = s * KEEP + 1 - KEEP;
    else if (d < end && !waits.has(d)) s *= KEEP;
    out.push(s * 100);
  }
  return out;
}

/** The number of days ticked. */
export const total = (ticks: Ticks, name: string) => Object.keys(ticks).filter((d) => has(ticks, d, name)).length;

export const ticked = has;

/** Every step is done. A project without tasks is not finished. */
export const finished = (g: { steps: { done: boolean }[] }) => g.steps.length > 0 && g.steps.every((s) => s.done);

/** The weeks of a month, Monday first; days outside it are null. */
export function monthCells(year: number, month: number): (string | null)[][] {
  const first = new Date(year, month, 1);
  const days = new Date(year, month + 1, 0).getDate();
  const lead = (first.getDay() + 6) % 7;
  const cells: (string | null)[] = [...Array(lead).fill(null), ...Array.from({ length: days }, (_, i) => ymd(new Date(year, month, i + 1)))];
  while (cells.length % 7) cells.push(null);
  return Array.from({ length: cells.length / 7 }, (_, w) => cells.slice(w * 7, w * 7 + 7));
}

export type Session = { date: string; time: string; minutes: number; what: string };

/** The minutes of a focus session as they are typed: "50" or "50 min", from 1 to 300. Null for anything else. */
export function lengthOf(typed: string): number | null {
  const m = /^\s*(\d{1,3})\s*(?:m|min|minutes?)?\s*$/i.exec(typed), n = m ? +m[1] : 0;
  return n >= 1 && n <= 300 ? n : null;
}

/** The line for a session that ran from `start` to `at`, `end` at most (ms). Null under one minute. */
export function focused(start: number, end: number, at: number): Session | null {
  const minutes = Math.floor((Math.min(at, end) - start) / 60_000), s = new Date(start);
  return minutes < 1 ? null : { date: ymd(s), time: `${String(s.getHours()).padStart(2, "0")}:${String(s.getMinutes()).padStart(2, "0")}`, minutes, what: "" };
}

/** 95 minutes as "1h 35m", 50 as "50m". */
export const hm = (m: number) => (m >= 60 ? `${Math.floor(m / 60)}h${m % 60 ? ` ${m % 60}m` : ""}` : `${m}m`);

/** The clock time a to-do ends in, as "15:00", also the start of "15:00-15:45" and "15:00 - 15:45": a reminder comes 15 minutes before it. "" when there is none. As `time_at_end` in remind.rs. */
export function clock(text: string) {
  const m = /\S\s+(\d{1,2}):(\d\d)(?:\s*[-–]\s*\d{1,2}:\d\d)?\s*$/.exec(text);
  return m && +m[1] < 24 && +m[2] < 60 ? `${m[1].padStart(2, "0")}:${m[2]}` : "";
}

/** "Today", "Tomorrow", "Yesterday", else like "Tue 22 Dec", with the year when it is not this one. */
export function when(date: string, today: string) {
  const n = between(today, date);
  if (n === 0) return "Today";
  if (n === 1) return "Tomorrow";
  if (n === -1) return "Yesterday";
  const d = parse(date);
  const o: Intl.DateTimeFormatOptions = { weekday: "short", day: "numeric", month: "short" };
  if (d.getFullYear() !== parse(today).getFullYear() && Math.abs(n) > 60) o.year = "numeric";
  return fmtDate(d, o);
}
