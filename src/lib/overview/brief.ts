// The Overview's pure helpers: due-soon list, gym week, the "how you are doing" line, countdowns, visit counts.
// No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { between, plus, monday, hm } from "../plan-logic.ts";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { inWords, nearDue, nearHref, nearTag, nearText, type Near } from "../near-logic.ts";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { daysBetween, isLong, midnight, parseTime, type Timed } from "../calendar-time.ts";

export type Due = { text: string; date: string; tag: string; href: string; days: number };
type Task = { text: string; done: boolean; date: string | null; goal: string };

/** Open dated items, the last days of projects and papers from `today - 3` (overdue shows) to `within` days ahead, soonest first.
    A date whose reminder has just started comes last, and has a place also when the week is full. */
export function dueSoon(tasks: Task[], ends: { title: string; by: string }[], today: string, within = 7, max = 5, near: Near[] = []): Due[] {
  const kind = (g: string) => (g.startsWith("Project") ? "/plan/projects" : "/plan/todo");
  const all = [
    ...tasks.filter((t) => !t.done && t.date).map((t) => ({ text: t.text, date: t.date!, tag: t.goal || "To-do", href: kind(t.goal) })),
    ...ends.map((p) => ({ text: p.title, date: p.by, tag: "Project", href: "/plan/projects" })),
  ];
  const rows = [
    ...all.map((d) => ({ ...d, days: between(today, d.date) })).filter((d) => d.days >= -3 && d.days <= within),
    ...nearDue(near, today, within).map((n) => ({ text: nearText(n, today), date: n.date, tag: nearTag(n), href: nearHref(n), days: between(today, n.date) })),
  ].sort((a, b) => a.days - b.days || a.text.localeCompare(b.text));
  const top = rows.slice(0, max), fresh = rows.find((d) => d.days > within);
  return fresh && !top.includes(fresh) ? [...top.slice(0, max - 1), fresh] : top;
}

export type GymDay = { name: string; date: string; done: string[]; today: boolean; past: boolean };

/** Monday to Sunday of this week, each with the workouts done that day. */
export function gymWeek(sessions: { date: string; routine: string }[], today: string): GymDay[] {
  const mon = monday(today);
  return ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map((name, i) => {
    const date = plus(mon, i);
    return { name, date, done: sessions.filter((s) => s.date === date).map((s) => s.routine || "Free session"), today: date === today, past: date < today };
  });
}

/** "in 25 min", "in 2 h 10 min", "in 3 days"; "now" inside the first minute. */
export function countdown(ms: number): string {
  const m = Math.floor(ms / 60_000);
  if (m < 1) return "now";
  if (m < 60) return `in ${m} min`;
  if (m < 1440) return `in ${Math.floor(m / 60)} h${m % 60 ? ` ${m % 60} min` : ""}`;
  const d = Math.floor(m / 1440);
  return `in ${d} ${d === 1 ? "day" : "days"}`;
}

/** "35 min left", "5 h left"; "ends now" inside the last minute. */
export const left = (ms: number) => (ms < 60_000 ? "ends now" : `${countdown(ms).slice(3)} left`);

/** What is not over, in the order it matters: today's hours, today's whole days, tomorrow the same way. What runs over days and began
 *  before today stands last, the one that ends first before the others: a holiday of two weeks must not push the day away. */
export function comingUp<E extends Timed>(events: E[], now: number): E[] {
  const today = midnight(new Date(now));
  const key = (ev: E) => {
    const s = parseTime(ev.start, ev.all_day), e = +parseTime(ev.end, ev.all_day), whole = ev.all_day || isLong(ev);
    if (whole && s < today) return [9, 0, e];
    return [Math.max(0, daysBetween(today, s)), whole ? 1 : 0, +s];
  };
  return events.filter((ev) => +parseTime(ev.end, ev.all_day) > now).map((ev) => ({ ev, k: key(ev) }))
    .sort((a, b) => a.k[0] - b.k[0] || a.k[1] - b.k[1] || a.k[2] - b.k[2]).map((x) => x.ev);
}

/** What the first card is about: the event that runs now, until the next one is 10 minutes away. Else the next one, or what lasts all day.
 *  Of two that run, the one that began last. `on` says it runs. */
export function nowNext<E extends Timed>(events: E[], now: number): { ev: E; on: boolean } | null {
  const open = comingUp(events, now), hours = open.filter((ev) => !ev.all_day && !isLong(ev));
  const on = hours.findLast((ev) => Date.parse(ev.start) <= now), next = hours.find((ev) => Date.parse(ev.start) > now);
  if (on && !(next && Date.parse(next.start) - now <= 600_000)) return { ev: on, on: true };
  const it = next ?? open[0];
  return it ? { ev: it, on: false } : null;
}

/** In the evening: the events of tomorrow, its hours before its whole days. Null while something of today still runs or comes. */
export function tomorrowStarts<E extends Timed>(events: E[], now: number): E[] | null {
  const today = midnight(new Date(now)), open = comingUp(events, now), hours = (ev: E) => !ev.all_day && !isLong(ev);
  const day = (ev: E) => daysBetween(today, parseTime(ev.start, ev.all_day));
  if (open.some((ev) => hours(ev) && day(ev) <= 0)) return null;
  const next = open.filter((ev) => day(ev) === 1);
  return [...next.filter(hours), ...next.filter((ev) => !hours(ev))];
}

/** What the first card shows: one event, and the next three small under it. `next` is there in the evening (`night`), when it is about tomorrow. */
export function firstCard<E extends Timed & { id: string }>(events: E[], now: number, night: boolean): { next: E[] | null; pick: { ev: E; on: boolean } | null; rest: E[] } {
  const next = night ? tomorrowStarts(events, now) : null, pick = next ? (next[0] ? { ev: next[0], on: false } : null) : nowNext(events, now);
  return { next, pick, rest: (next ?? comingUp(events, now)).filter((e) => e.id !== pick?.ev.id).slice(0, 3) };
}

/** "Today", "Tomorrow", "in 3 days" or "2 days ago" for a day count. */
/** The same for a day that can be months away. */
export const dueWord = (d: Due, today: string) => (d.days > 13 ? inWords(d.date, today) : dayWord(d.days));
export const dayWord = (n: number) => (n === 0 ? "Today" : n === 1 ? "Tomorrow" : n === -1 ? "Yesterday" : n > 0 ? `in ${n} days` : `${-n} days ago`);

export type Doing = { weekPct: number | null; focus: number; gymWeek: number };

/** One short line from data already kept; empty when there is none. No streak: Overview counts no days in a row. */
export function doing(d: Doing): string {
  const p: string[] = [];
  if (d.weekPct !== null) p.push(`habits ${d.weekPct}% this week`);
  if (d.focus) p.push(`${hm(d.focus)} of focus`);
  if (d.gymWeek) p.push(`${d.gymWeek} ${d.gymWeek === 1 ? "workout" : "workouts"}`);
  return p.length ? p[0][0].toUpperCase() + p.join(", ").slice(1) + "." : "";
}

/** Visit counts per route, kept in this app only. */
export type Visits = Record<string, number>;

/** The page a path belongs to: the longest of `hrefs` it sits under, or null. */
export const pageOf = (path: string, hrefs: string[]) =>
  hrefs.filter((h) => h !== "/" && (path === h || path.startsWith(h + "/"))).sort((a, b) => b.length - a.length)[0] ?? null;

export const bump = (v: Visits, path: string, hrefs: string[]): Visits => {
  const h = pageOf(path, hrefs);
  return h ? { ...v, [h]: (v[h] ?? 0) + 1 } : v;
};
