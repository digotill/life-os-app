// Time maths for the Schedule. Positions are wall-clock minutes after local midnight,
// so on a clock-change day 9:00 still sits at the 9:00 line.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtDate, fmtTime } from "./fmt.ts";
// @ts-expect-error as above
import { readDay } from "./ui/date.ts";

export const STEP = 15;

export const snap = (min: number, step = STEP) => Math.round(min / step) * step;

export const midnight = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate());

/** Local midnight `n` days after `d`. */
export const addDays = (d: Date, n: number) => new Date(d.getFullYear(), d.getMonth(), d.getDate() + n);

/** Wall-clock minutes of `t` after the midnight that starts `day`. Below 0 or above 1440 on other days. */
export function minutesInDay(t: Date, day: Date): number {
  const days = Math.round((midnight(t).getTime() - midnight(day).getTime()) / 864e5);
  return days * 1440 + t.getHours() * 60 + t.getMinutes();
}

/** The moment `min` wall-clock minutes after the midnight that starts `day`. */
export const atMinutes = (day: Date, min: number) => new Date(day.getFullYear(), day.getMonth(), day.getDate(), 0, min);

/** Monday 00:00 of the week that holds `day`, and the Monday after. */
export function weekRange(day: Date): [Date, Date] {
  const monday = addDays(day, -((day.getDay() + 6) % 7));
  return [monday, addDays(monday, 7)];
}

/** Whole days from `a`'s date to `b`'s; rounding keeps a clock-change day at one day. */
export const daysBetween = (a: Date, b: Date) => Math.round((midnight(b).getTime() - midnight(a).getTime()) / 864e5);

/** The Monday-to-Monday weeks that hold `day`'s month: what the month grid shows. */
export function monthRange(day: Date): [Date, Date] {
  return [weekRange(new Date(day.getFullYear(), day.getMonth(), 1))[0], weekRange(new Date(day.getFullYear(), day.getMonth() + 1, 0))[1]];
}

export type View = "day" | "week" | "month";

/** The day one view-step on (`dir` 1) or back (-1). A month step keeps the date, cut to the month's end: 31 Jan to 28 Feb. */
export function step(view: View, day: Date, dir: number): Date {
  if (view !== "month") return addDays(day, dir * (view === "week" ? 7 : 1));
  const last = new Date(day.getFullYear(), day.getMonth() + dir + 1, 0).getDate();
  return new Date(day.getFullYear(), day.getMonth() + dir, Math.min(day.getDate(), last));
}

export type Timed = { start: string; end: string; all_day: boolean };

/** Each event once. One that stands in two of the user's calendars, as after an invitation, comes twice with one id. */
export function once<E extends { id: string }>(events: E[]): E[] {
  const seen = new Set<string>();
  return events.filter((e) => !seen.has(e.id) && seen.add(e.id));
}

/** Wall-clock minutes from an event's first midnight to its start and to its end. */
const spanOf = (ev: Timed) => { const s = new Date(ev.start), e = new Date(ev.end); return [minutesInDay(s, s), minutesInDay(e, s)]; };

/** A timed event of a day or more that runs past midnight, such as a conference. It is drawn as a bar over its days, like an all-day one. */
export function isLong(ev: Timed): boolean {
  if (ev.all_day) return false;
  const [s, e] = spanOf(ev);
  return e - s >= 1440 && e > 1440;
}

/** Timed events drawn on `day`, in wall-clock minutes. One that crosses midnight is clipped and not `whole`, so it cannot be dragged;
 *  `begun` says it came from the day before. Long ones are bars. */
export function timedOn<T extends Timed>(events: T[], day: Date) {
  const from = midnight(day).getTime(), to = addDays(day, 1).getTime();
  // The cheap look first: a month asks this for 42 days, each with every event.
  return events
    .filter((ev) => !ev.all_day && Date.parse(ev.start) < to && Date.parse(ev.end) >= from && !isLong(ev))
    .map((ev) => ({ ...ev, s: minutesInDay(new Date(ev.start), day), e: minutesInDay(new Date(ev.end), day) }))
    .filter((ev) => ev.e > 0 || ev.s >= 0)
    .map((ev) => ({ ...ev, begun: ev.s < 0, whole: ev.s >= 0 && ev.e <= 1440, s: Math.max(0, ev.s), e: Math.min(1440, Math.max(ev.e, ev.s + STEP)) }));
}

/** The days an event from minute `s` to `e` covers when it is made all day. A late night stays one day. */
export const daysFor = (s: number, e: number) => (e - s >= 1440 ? Math.ceil(e / 1440) : 1);

/** A typed end time as minutes after the start day's midnight. `was` is the end when the typing began: an event over days
 *  keeps its last day, any other end at or before the start `s` means the next day. */
export function endAt(typed: number, s: number, was: number): number {
  if (was - s >= 1440) return Math.max(typed + Math.floor(was / 1440) * 1440, s + STEP);
  return typed <= s ? typed + 1440 : typed;
}

/** What a block says of its time on `day`: the real times, never the midnight it is cut at. "09:00 – 10:30", "22:00 – 06:00" and the morning after "until 06:00". */
export function timesOn(ev: Timed, day: Date): { short: string; full: string; spoken: string } {
  const [s, e] = [new Date(ev.start), new Date(ev.end)];
  const name = (d: Date) => `${fmtDate(d, { weekday: "long" })} ${hhmm(d)}`;
  const spoken = `${name(s)} to ${daysBetween(s, e) ? name(e) : hhmm(e)}`;
  if (daysBetween(s, day) > 0 && e >= addDays(day, 1)) return { short: "All day", full: "All day", spoken };
  if (daysBetween(s, day) > 0) return { short: `until ${hhmm(e)}`, full: `until ${hhmm(e)}`, spoken };
  return { short: hhmm(s), full: `${hhmm(s)} – ${hhmm(e)}`, spoken };
}

// ---- The time line: the whole day in the window, each of its 24 hours as tall as the next ----

/** The minutes of a day. */
export const DAY_MIN = 1440;
/** The least height of a block: one line of text. */
export const MIN_EV = 18;

/** The minutes, in steps, that a drag of `dy` pixels is, at `px` pixels a minute. */
export const dragged = (dy: number, px: number) => snap(dy / px);

/** The hours that get a label: each one, or as many of them as have room for the words. Every hour has its line. */
export const labelled = (px: number) => [1, 2, 3, 4].find((n) => n * 60 * px >= 15) ?? 6;

/** The same under a finger, and the height round a block's middle where a press counts for it. */
export const MIN_EV_TOUCH = 28;
const PRESS = 44;

/** The short block a finger means when it lands on empty time just beside it. `x` goes from 0 to 1 over the day's column. */
export const beside = <T extends { s: number; e: number; col: number; cols: number }>(laid: T[], x: number, y: number, px: number, min: number) =>
  laid.find((it) => {
    const top = it.s * px, h = Math.max(min, it.e * px - top - 2);
    return h < PRESS && Math.abs(y - top - h / 2) <= PRESS / 2 && Math.floor(x * it.cols) === it.col;
  });

/** The fields of `now` that differ from `was`. */
export const changes = <T extends object>(was: T, now: T) =>
  Object.fromEntries(Object.entries(now).filter(([k, v]) => JSON.stringify(v) !== JSON.stringify(was[k as keyof T]))) as Partial<T>;

/** What a card changed, on the event as it is now. A card can open from the saved copy: a note, a title or a time that comes in
 *  while it stands open stays, or a save would write the old one over it. Two new notes: both stay, under each other. */
export function onto<T extends Timed & { note?: string }>(opened: T, mine: T, now: T): T {
  const own: Partial<T> = changes(opened, mine), times = "start" in own || "end" in own || "all_day" in own;
  const two = "note" in own && now.note !== opened.note && now.note !== mine.note;
  return { ...now, ...own, ...(times ? { start: mine.start, end: mine.end, all_day: mine.all_day } : {}), ...(two ? { note: [now.note, mine.note].filter(Boolean).join("\n") } : {}) };
}

/** `lanes` for blocks never under `min` tall: a short one holds its lane for as long as it is drawn. */
export function drawnLanes<T extends { s: number; e: number }>(items: T[], px: number, min = MIN_EV) {
  // Not named `end`: an event already has one, its own time.
  const drawn = items.map((it) => ({ ...it, real: it.e, e: Math.max(it.e, it.s + min / px) }));
  return lanes(drawn).map(({ real, ...it }) => ({ ...it, e: real }));
}

/** All-day events that cover `day`, and the long ones that touch it. */
export const allDayOn = <T extends Timed>(events: T[], day: Date) =>
  events.filter((ev) => (ev.all_day || isLong(ev)) && parseTime(ev.start, ev.all_day) < addDays(day, 1) && parseTime(ev.end, ev.all_day) > midnight(day));

/** For each of `n` days from `from`: what lasts all day on it, then what starts on it by time. A late night stands on the day it starts.
 *  One look at each event, so a month of hundreds is quick. */
export function perDay<T extends Timed>(events: T[], from: Date, n: number): T[][] {
  const out = Array.from({ length: n }, () => ({ whole: [] as T[], timed: [] as T[] }));
  for (const ev of events) {
    const over = ev.all_day || isLong(ev), [a, b] = daysOf(ev);
    const s = daysBetween(from, a), e = over ? daysBetween(from, b) : s + 1;
    for (let i = Math.max(0, s); i < Math.min(n, e); i++) out[i][over ? "whole" : "timed"].push(ev);
  }
  return out.map((d) => [...d.whole, ...d.timed.sort((a, b) => Date.parse(a.start) - Date.parse(b.start))]);
}

/** Bars over `n` days from `from`: days `s` to `e` (end not included) on line `row`. `head` and `tail` say the run starts or ends in view. */
export function barsIn<R extends { from: Date; to: Date }>(items: R[], from: Date, n: number) {
  const end = addDays(from, n);
  const bars = items
    .map((run) => ({ run, s: Math.max(0, daysBetween(from, run.from)), e: Math.min(n, daysBetween(from, run.to)), head: run.from >= from, tail: run.to <= end }))
    .filter((b) => b.e > b.s);
  // Lanes packs overlapping spans side by side; turned on its side, a lane is a line.
  return lanes(bars).map(({ col, cols, ...b }) => ({ ...b, row: col }));
}

// ---- the user's title marks, and runs of days ----

export type Kind = "event" | "period" | "birthday";

/** The user's marks in a title: "-Exam season" is a period, "*Mum" a birthday. `name` drops the mark. */
export function mark(title: string): { kind: Kind; name: string } {
  const t = title.trim();
  const name = t.slice(1).trim();
  if (name && t[0] === "-") return { kind: "period", name };
  if (name && t[0] === "*") return { kind: "birthday", name };
  return { kind: "event", name: t };
}

const TONES = ["--ring-1", "--ring-3", "--ring-4", "--ring-5", "--ring-6"];

/** One colour per name, the same every time; birthdays are gold. */
export function tone(name: string, kind: Kind): string {
  if (kind === "birthday") return "var(--gold)";
  let h = 0;
  for (const c of name.toLowerCase()) h = (h * 31 + c.codePointAt(0)!) >>> 0;
  return `var(${TONES[h % TONES.length]})`;
}

/** The days an event touches: the midnight it starts on to the midnight after its last moment. */
export function daysOf(ev: Timed): [Date, Date] {
  const s = parseTime(ev.start, ev.all_day);
  const e = parseTime(ev.end, ev.all_day);
  if (ev.all_day) return [s, e > s ? e : addDays(s, 1)];
  return [midnight(s), addDays(midnight(new Date(Math.max(+s, +e - 1))), 1)];
}

type Marked = Timed & { id: string; title: string; recurring_id?: string };
/** `timed`: it has blocks in the hours too, so it needs no card beside the day. */
export type Run<T> = { key: string; name: string; kind: Kind; from: Date; to: Date; events: T[]; tone: string; timed: boolean; long: boolean; band: boolean };

/**
 * All-day, overnight and "-" events joined into runs: one repeating event, or one all-day title, on touching days is one run.
 * A long timed event is a run of its own.
 * A timed event that starts and ends on one day never joins, also when it repeats: each day has its own.
 * A run is a `band` (drawn as one bar across its days) when it is a period or covers days.
 * Timed events that are not a band are left out: they stay plain events.
 */
export function runs<T extends Marked>(events: T[]): Run<T>[] {
  const groups = new Map<string, T[]>();
  for (const ev of events) {
    const m = mark(ev.title);
    const named = ev.all_day || m.kind === "period";
    if (!named && daysBetween(...daysOf(ev)) < 2) continue;
    const key = ev.recurring_id ? `r:${ev.recurring_id}` : named ? `t:${m.kind}:${m.name}` : isLong(ev) ? `e:${ev.id}` : null;
    if (key) groups.set(key, [...(groups.get(key) ?? []), ev]);
  }
  const out: Run<T>[] = [];
  for (const [key, evs] of groups) {
    let cur: Run<T> | null = null;
    for (const { ev, d } of evs.map((ev) => ({ ev, d: daysOf(ev) })).sort((a, b) => +a.d[0] - +b.d[0])) {
      if (cur && d[0] <= cur.to) {
        cur.events.push(ev);
        if (d[1] > cur.to) cur.to = d[1];
        continue;
      }
      const m = mark(ev.title);
      cur = { key: `${key}@${ymd(d[0])}`, name: m.name, kind: m.kind, from: d[0], to: d[1], events: [ev], tone: tone(m.name, m.kind), timed: !ev.all_day, long: isLong(ev), band: false };
      out.push(cur);
    }
  }
  for (const r of out) r.band = r.kind === "period" || r.events.length > 1 || daysBetween(r.from, r.to) > 1;
  return out.filter((r) => !r.timed || r.band).sort((a, b) => +a.from - +b.from || +b.to - +a.to);
}

const dm = (d: Date) => fmtDate(d, { day: "numeric", month: "short" });

/** "21 to 24 Dec", "21 Dec to 3 Jan", or "21 Dec" for one day. `to` is the day after the last. */
export function spanLabel(from: Date, to: Date): string {
  const last = addDays(to, -1);
  if (daysBetween(from, last) <= 0) return dm(from);
  return from.getMonth() === last.getMonth() ? `${from.getDate()} to ${dm(last)}` : `${dm(from)} to ${dm(last)}`;
}

/** The quiet part of a bar after its name: "21 Dec to 3 Jan", "07:00 · 20 to 24 Dec"; empty for a one-day event. */
export const runWhen = (r: Run<Timed>) =>
  r.band ? [r.timed ? hhmm(new Date(r.events[0].start)) : "", spanLabel(r.from, r.to)].filter(Boolean).join(" · ") : "";

/** The first of the month `n` months after `d`'s month. */
export const addMonths = (d: Date, n: number) => new Date(d.getFullYear(), d.getMonth() + n, 1);

/** All-day dates come as YYYY-MM-DD; `new Date()` would read them as UTC. */
export function parseTime(s: string, allDay: boolean): Date {
  if (!allDay) return new Date(s);
  const [y, m, d] = s.split("-").map(Number);
  return new Date(y, m - 1, d);
}

/** Move by `delta` minutes, or with `resize` move only the end. Keeps at least one step and stays inside the day. */
export function shift(s: number, e: number, delta: number, resize: boolean): [number, number] {
  if (resize) return [s, Math.min(1440, Math.max(s + STEP, e + delta))];
  const d = Math.min(Math.max(delta, -s), 1440 - e);
  return [s + d, e + d];
}

/** Side-by-side columns for overlapping events: `col` is the lane, `cols` the lanes in its cluster. */
export function lanes<T extends { s: number; e: number }>(items: T[]): (T & { col: number; cols: number })[] {
  const sorted = [...items].sort((a, b) => a.s - b.s || b.e - a.e);
  const out: (T & { col: number; cols: number })[] = [];
  let cluster: (T & { col: number; cols: number })[] = [];
  let ends: number[] = [];
  let clusterEnd = -Infinity;
  const close = () => {
    for (const c of cluster) c.cols = ends.length;
    cluster = [];
    ends = [];
  };
  for (const it of sorted) {
    if (it.s >= clusterEnd) close();
    let col = ends.findIndex((end) => end <= it.s);
    if (col < 0) col = ends.push(0) - 1;
    ends[col] = it.e;
    const placed = { ...it, col, cols: 1 };
    cluster.push(placed);
    out.push(placed);
    clusterEnd = Math.max(clusterEnd, it.e);
  }
  close();
  return out;
}

export const hhmm = (d: Date) => fmtTime(d, { hour: "2-digit", minute: "2-digit" });

export const toHHMM = (min: number) => `${String(Math.floor(min / 60) % 24).padStart(2, "0")}:${String(min % 60).padStart(2, "0")}`;

/** The hour a new day begins for the one who lives it: before it, it is still the night of the day before. */
export const DAWN = 4;
export const greeting = (hour: number) => (hour < DAWN ? "Good night" : hour < 12 ? "Good morning" : hour < 18 ? "Good afternoon" : "Good evening");

/** Local date as an all-day event has it, YYYY-MM-DD. */
export const ymd = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;

/** "1 h 30", "45 min". */
export function duration(min: number): string {
  const h = Math.floor(min / 60);
  const m = min % 60;
  return h ? (m ? `${h} h ${m}` : `${h} h`) : `${m} min`;
}

/** A typed clock time to minutes: "18:30", "1830", "18", "6pm", "6.30pm", "24:00". Null when it is not one. */
export function parseClock(text: string): number | null {
  const m = /^\s*(\d{1,2})(?:[:.]?(\d{2}))?\s*([ap])?\.?m?\.?\s*$/i.exec(text);
  if (!m) return null;
  const [h, min] = [Number(m[1]), Number(m[2] ?? 0)];
  return toMinutes(h, min, m[3]?.toLowerCase() as "a" | "p" | undefined);
}

function toMinutes(h: number, m: number, mer?: "a" | "p"): number | null {
  if (m > 59) return null;
  if (mer) return h < 1 || h > 12 ? null : (h % 12) * 60 + m + (mer === "p" ? 720 : 0);
  if (h === 24 && m === 0) return 1440;
  return h > 23 ? null : h * 60 + m;
}

/** The first free half hour at or after `from`, made `len` long when that is free too. Busy all day: the half hour after `from`. */
export function nextFree(busy: { s: number; e: number }[], from: number, len = 60): [number, number] {
  const free = (s: number, e: number) => busy.every((b) => b.e <= s || b.s >= e);
  let s = Math.min(Math.ceil(from / 30) * 30, 1410);
  for (let t = s; t + 30 <= 1440; t += 30) if (free(t, t + 30)) { s = t; break; }
  return [s, free(s, s + len) && s + len <= 1440 ? s + len : s + 30];
}

/** A piece of a typed line that was read, from place `a` to `b`. */
export type Mark = { kind: "day" | "time" | "range" | "length"; a: number; b: number };
export type Quick = { title: string; date: Date | null; s: number | null; e: number | null; marks: Mark[]; /** a day stands there that is not read: nobody may guess one */ odd: boolean };

const DAYS = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];
// am/pm may stand apart ("6 pm"); a lone a or p must touch the digit ("6p"), so "2 a day" is no time.
const T = String.raw`(\d{1,2})(?:[:.](\d{2}))?(\s*[ap]m|[ap](?![a-z]))?`;
const RANGE = new RegExp(String.raw`(?:\bfrom\s+|\bat\s+|@\s*)?\b${T}\s*(?:-|–|\bto\b|\buntil\b|\btill\b)\s*${T}(?![\w:])`, "gi");
const SINGLE = new RegExp(String.raw`(?<![£$€])(?:\bat\s+|@\s*)?\b${T}(?![\w:])`, "gi"); // £3.50 is no time
const FOR = /\bfor\s+(\d+(?:\.\d+)?)\s*(h|hrs?|hours?|m|mins?|minutes?)\b/i;
// A day with a name of its own is no day of this week, and neither is the one of "every Friday" and "Friday the 13th".
const NAMED = String.raw`(?<!\b(?:every|each|every\s+other|every\s+second|black|good|holy|cyber|easter|palm|ash|maundy|shrove|pancake|super)\s+)`;
const DAY = new RegExp(String.raw`\b${NAMED}(?:(next|on|by|this|for)\s+)?${NAMED}((?:the\s+)?day\s+after\s+tomorrow|today|tonight|tomorrow|tmrw|${DAYS.join("|")})\b(?!['’]|\s+the\s+\d)`, "gi");
const MONTH = "(?:jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|june?|july?|aug(?:ust)?|sept?(?:ember)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)";
const NTH = String.raw`\d{1,2}(?:st|nd|rd|th)?`, SLASH = String.raw`\d{1,2}/\d{1,2}(?:/(?:\d{4}|\d{2}))?`;
const WHOLE = String.raw`\d{4}-\d{2}-\d{2}|\d{1,2}\.\d{1,2}\.\d{4}`; // "2027-01-03" as the files write it, "3.1.2027"
const DATED = `(?:\\((?:${WHOLE})\\)|${WHOLE}|(?:${NTH}\\s+(?:of\\s+)?${MONTH}|${MONTH}\\s+${NTH}|${SLASH})(?:,?\\s+\\d{4})?)`;
/** "3 jan", "Friday 3rd of January 2027", "jan 3", "3/1", "2027-01-03". */
const DATE = new RegExp(String.raw`(?<![\w£$€/.:–-])(?:(?:on|by|this|for)\s+)?(?:(?:${DAYS.map((d) => `${d}|${d.slice(0, 3)}`).join("|")}),?\s+)?${DATED}(?![\w/:]|\.\d|['’])`, "gi");
/** "3 to 5 jan", "until 3 jan" and "every friday": more than one day, or not the day itself. */
const SPAN = new RegExp(String.raw`(?:\d|${MONTH})\s*(?:-|–|\bto\b)\s*${DATED}|\b(?:until|till|since)\s+${DATED}|\b(?:every|each)\s+(?:(?:other|second)\s+)?(?:${DAYS.join("|")})\b|\b(?:${DAYS.join("|")})\s+the\s+\d`, "i");
// A short name is a day only where it touches a time: "fri 18:00", "7pm sat". Else it can be sun cream or a sat nav.
const SHORT = String.raw`\b${NAMED}(?:(next|on|by|this|for)\s+)?${NAMED}(mon|tues?|weds?|thu(?:rs?)?|fri|sat|sun)`;
const BEFORE = new RegExp(String.raw`${SHORT}(?=\.?,?\s*$)`, "i"), AFTER = new RegExp(String.raw`^\s*,?\s*${SHORT}(?=\s*(?:$|[,.!?)]))`, "i");
const AHEAD = /\bin\s+(an?|one|two|three|\d{1,2})\s+(day|week)s?\b(?:['’]?\s+time\b)?/i;
/** Words for a day that nobody reads here. */
const VAGUE = /\b(?:tues?|weds|thu(?:rs?)?|fri|yesterday|weekend|(?:next|this)\s+(?:week|month|year)|(?:on|by)\s+the\s+\d{1,2}(?:st|nd|rd|th)|in\s+\S+\s+(?:day|week|month|year)s?|(?:every|each)\s+(?:mon|tue|wed|thu|fri|sat|sun))\b/i;
/** What is left of a line when pieces were cut out of it. */
export const tidy = (text: string) => text.replace(/\s+/g, " ").replace(/^[\s,:;–-]+|[\s,–-]+$/g, "").replace(/ ([,;:.!?])(?=\s|$)/g, "$1").replace(/\s+(at|on|from)$/i, "").trim();
/** A line with `m` made empty. Every other piece keeps its place. */
export const cutOut = (text: string, m: { a: number; b: number }) => text.slice(0, m.a) + " ".repeat(m.b - m.a) + text.slice(m.b);

/**
 * Natural quick add: "Gym 18:00-19:30", "Dinner tomorrow 8pm", "Call Sam friday at 3:15pm for 30m".
 * A time needs a colon or am/pm, so "Problem sheet 7" stays a title, and one with a point needs am/pm or "at": "Lunch 12.50" is money.
 * Minutes are on `date`'s day.
 * `off` holds pieces, in small letters, that were taken back: they stay words.
 */
export function quickParse(text: string, today: Date, off: string[] = []): Quick {
  let rest = text;
  const marks: Mark[] = [];
  const cut = (m: RegExpExecArray | RegExpMatchArray, kind: Mark["kind"]) => {
    const mark = { kind, a: m.index!, b: m.index! + m[0].length };
    marks.push(mark);
    rest = cutOut(rest, mark);
  };
  const isOff = (m: RegExpMatchArray) => off.includes(m[0].toLowerCase());
  let s: number | null = null;
  let e: number | null = null;

  const sum = (m: RegExpMatchArray) => /\d\.\d/.test(m[0]) && !/^(?:at|from|@)|[ap]m?$|\d[ap]\b|[ap]m\b/i.test(m[0]);
  const mer = (g?: string) => g?.trim()[0].toLowerCase() as "a" | "p" | undefined;
  const other = (m: "a" | "p") => (m === "p" ? "a" : "p");
  // The first match that is a real time, not just the first match: "Read 3 chapters at 8pm".
  for (const r of rest.matchAll(RANGE)) {
    if (!(r[2] || r[3] || r[5] || r[6]) || isOff(r) || sum(r)) continue;
    let [sm, em] = [mer(r[3]), mer(r[6])];
    // One side's am/pm goes to the other ("6-7pm", "7pm-9"), flipped when that puts the end first ("11-1pm", "10pm-12").
    if (!sm && em && Number(r[1]) <= 12) {
      const tryS = toMinutes(Number(r[1]), Number(r[2] ?? 0), em);
      const tryE = toMinutes(Number(r[4]), Number(r[5] ?? 0), em);
      sm = tryS !== null && tryE !== null && tryS >= tryE ? other(em) : em;
    } else if (sm && !em && Number(r[4]) <= 12) {
      const tryS = toMinutes(Number(r[1]), Number(r[2] ?? 0), sm);
      const tryE = toMinutes(Number(r[4]), Number(r[5] ?? 0), sm);
      em = tryS !== null && tryE !== null && tryE <= tryS ? other(sm) : sm;
    }
    const [a, b] = [toMinutes(Number(r[1]), Number(r[2] ?? 0), sm), toMinutes(Number(r[4]), Number(r[5] ?? 0), em)];
    if (a === null || b === null) continue;
    [s, e] = [a, b <= a ? b + 1440 : b]; // ends after midnight
    cut(r, "range");
    break;
  }
  if (s === null) {
    for (const one of rest.matchAll(SINGLE)) {
      if (!(one[2] || one[3]) || isOff(one) || sum(one)) continue;
      s = toMinutes(Number(one[1]), Number(one[2] ?? 0), mer(one[3]));
      if (s !== null) { cut(one, "time"); break; }
    }
  }
  const f = FOR.exec(rest);
  if (f && s !== null && e === null) {
    const n = Number(f[1]) * (/^h/i.test(f[2]) ? 60 : 1);
    if (n > 0) {
      e = s + Math.round(n);
      cut(f, "length");
    }
  }

  let date: Date | null = null;
  const span = SPAN.test(rest), d = [...rest.matchAll(DAY)].find((m) => !isOff(m));
  const on = span ? [] : [...rest.matchAll(DATE)].filter((m) => !isOff(m) && !/\b24\/7$/.test(m[0]));
  const at = on.map((m) => ({ m, v: readDay(m[0].toLowerCase().replace(/^(?:on|by|this|for)\s+/, "").replace(/\bof\s+/, "").replace(/[()]/g, ""), today) })).find((x) => x.v);
  if (at && !(d && d.index < at.m.index)) {
    date = parseTime(at.v!, true);
    cut(at.m, "day");
  } else if (d) {
    const word = d[2].toLowerCase();
    const base = midnight(today);
    if (word === "today" || word === "tonight") date = base;
    else if (/^(?:the\s+)?day\s/.test(word)) date = addDays(base, 2);
    else if (word === "tomorrow" || word === "tmrw") date = addDays(base, 1);
    else {
      let n = (DAYS.indexOf(word) - base.getDay() + 7) % 7;
      if (n === 0 && d[1]?.toLowerCase() === "next") n = 7;
      date = addDays(base, n);
    }
    cut(d, "day");
  } else if (s !== null && !span && !on.length) {
    const time = marks[0], near = BEFORE.exec(rest.slice(0, time.a)), next = near ?? AFTER.exec(rest.slice(time.b)), ahead = AHEAD.exec(rest);
    const base = midnight(today);
    if (next) {
      const words = next[0].replace(/^[\s,]+/, ""), a = (near ? 0 : time.b) + next.index + next[0].length - words.length;
      const n = (DAYS.findIndex((x) => x.startsWith(next[2].slice(0, 3).toLowerCase())) - base.getDay() + 7) % 7;
      if (!off.includes(words.toLowerCase())) { date = addDays(base, n || (next[1]?.toLowerCase() === "next" ? 7 : 0)); cut(Object.assign([words] as unknown as RegExpMatchArray, { index: a }), "day"); }
    } else if (ahead && !isOff(ahead)) {
      date = addDays(base, (Number(ahead[1]) || { one: 1, two: 2, three: 3 }[ahead[1].toLowerCase()] || 1) * (/^w/i.test(ahead[2]) ? 7 : 1));
      cut(ahead, "day");
    }
  }

  return { title: tidy(rest), date, s, e, marks, odd: !date && (span || on.length > 0 || VAGUE.test(rest)) };
}

/** The event of a run that covers `day`, else its first: what a click on the run's bar opens. */
export const instanceOn = <T extends Timed>(r: Run<T>, day: Date) =>
  r.events.find((e) => {
    const [a, b] = daysOf(e);
    return a <= day && b > day;
  }) ?? r.events[0];

/** The day kept as "2026-12-23 2026-12-22": the day shown, and the date it was picked on. On another date it is over, and it is today. */
export function dayKept(kept: string | null, now: Date): Date {
  const [day, on] = (kept ?? "").split(" ");
  return on === ymd(now) && /^\d{4}-\d\d-\d\d$/.test(day) ? parseTime(day, true) : midnight(now);
}

/** Where `day` stands in a run of days (`to` is the day after the last): the words for its card, and how far along it is (0 when it has no bar). */
export function dayCount(from: Date, to: Date, day: Date, today: Date): { text: string; part: number } {
  const total = daysBetween(from, to);
  const n = daysBetween(from, day) + 1;
  if (n > total) return { text: `Ended ${dm(addDays(to, -1))}`, part: 0 };
  if (n >= 1) {
    if (total > 1) return { text: `Day ${n} of ${total}`, part: n / total };
    return { text: daysBetween(today, day) === 0 ? "Today" : "All day", part: 0 };
  }
  // "Tomorrow" counts from today; on another day the card names the date.
  if (daysBetween(today, day) !== 0) return { text: total > 1 ? `Starts ${dm(from)}` : dm(from), part: 0 };
  const ahead = 1 - n;
  return { text: ahead > 1 ? `In ${ahead} days` : total > 1 ? "Starts tomorrow" : "Tomorrow", part: 0 };
}

/** The runs that get a card beside `day`: its one-day events, then the running longer ones, then those that start within `ahead` days.
 *  A repeating timed event is left out: it is in the hours already. */
export function longThings<R extends { from: Date; to: Date; timed: boolean; long: boolean; kind: Kind }>(all: R[], day: Date, ahead = 7): R[] {
  const d = midnight(day);
  const rank = (r: R) => (r.from > d ? 2 : daysBetween(r.from, r.to) > 1 ? 1 : 0);
  return all
    .filter((r) => (!r.timed || r.long || r.kind === "period") && r.to > d && daysBetween(d, r.from) <= ahead)
    .sort((a, b) => rank(a) - rank(b) || +a.from - +b.from || +a.to - +b.to);
}
