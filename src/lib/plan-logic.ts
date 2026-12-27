// Pure date maths for the Goals, Habits, To-do, Focus and Year pages. No Tauri or $lib imports, so `npm test` runs it.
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
/** How strong a habit is, 0 to 100, for each day from its first tick to today. A tick adds a little, a missed day takes a little
    off, never all of it. Today is not missed yet, and a low day waits: it takes nothing off. */
export function strengths(ticks: Ticks, name: string, today: string, low: Record<string, unknown> = {}): number[] {
  const at = (day: string) => Date.parse(day) / 864e5; // midnight UTC, so each day is one whole number
  const on = new Set(Object.keys(ticks).filter((d) => d <= today && has(ticks, d, name)).map(at)), waits = new Set(Object.keys(low).map(at));
  const out: number[] = [], end = at(today);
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

/** Every step is done. A goal without steps is not finished. As `finished` in plan.rs. */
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

/** The line for a session that ran from `start` to `at`, `end` at most (ms). Null under one minute. */
export function focused(start: number, end: number, at: number): Session | null {
  const minutes = Math.floor((Math.min(at, end) - start) / 60_000), s = new Date(start);
  return minutes < 1 ? null : { date: ymd(s), time: `${String(s.getHours()).padStart(2, "0")}:${String(s.getMinutes()).padStart(2, "0")}`, minutes, what: "" };
}

/** Focus minutes on one day, in the week from `mon`, and for each of the 7 days ending today. */
export function focusTotals(log: Session[], today: string) {
  const sum = (f: (s: Session) => boolean) => log.filter(f).reduce((a, s) => a + s.minutes, 0);
  const mon = monday(today);
  return {
    today: sum((s) => s.date === today),
    week: sum((s) => s.date >= mon && s.date <= today),
    days: Array.from({ length: 7 }, (_, i) => { const d = plus(today, i - 6); return { date: d, minutes: sum((s) => s.date === d) }; }),
  };
}

/** 95 minutes as "1h 35m", 50 as "50m". */
export const hm = (m: number) => (m >= 60 ? `${Math.floor(m / 60)}h${m % 60 ? ` ${m % 60}m` : ""}` : `${m}m`);

/** The clock time a to-do ends in, as "15:00", also the start of "15:00-15:45" and "15:00 - 15:45": that is when the pill says it. "" when there is none. As `time_at_end` in remind.rs. */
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
  if (d.getFullYear() !== parse(today).getFullYear()) o.year = "numeric";
  return fmtDate(d, o);
}
