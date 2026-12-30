// The kinds that the view Details sorts a calendar into, and the one line each event, period or to-do gets there. No Tauri, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { addDays, daysBetween, mark, parseTime, toHHMM, ymd } from "../calendar-time.ts";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtDate } from "../fmt.ts";

export type Kind = "periods" | "travel" | "work" | "lessons" | "tasks" | "birthdays";
/** The colour picked for a kind stands in settings.json beside those of the calendars, under this name. */
export const colorId = (k: Kind) => `kind:${k}`;

type Cal = { id: string; name: string; primary?: boolean };
type Event = { id: string; calendar_id: string; title: string; start: string; end: string; all_day: boolean; recurring_id?: string };

// Work and lessons are a calendar with such a name: all in it counts, whatever its title. In the main calendar, where things land that got no
// place, the events that say so in their own name count too. They stay in the list of the main calendar as well.
const NAMED = {
  work: /\b(work|job|shifts?|rota|trabalho)\b/i,
  lessons: /\b(uni|university|college|school|lessons?|lectures?|classes|timetable|faculdade|escola|aulas?)\b/i,
};
const SAYS = {
  work: /^(at )?work\b(?! (on|out|through|with)\b)|\b(shift|rota)\b/i,
  lessons: /\b(lecture|seminar|tutorial|lesson|practical|workshop)\b|\blab\b(?! report)/i,
};
type Own = keyof typeof NAMED;

/** The calendars that are a kind as a whole, such as one called Uni. */
export const calsOf = <C extends Cal>(k: Kind, cals: C[]): C[] => (k in NAMED ? cals.filter((c) => NAMED[k as Own].test(c.name) && !(k === "lessons" && NAMED.work.test(c.name))) : []);

/** Which kind an event is, null when it is only one of its calendar's. An event of another calendar is never work or a lesson by its title. */
export function sorter(cals: Cal[]): (e: Event) => Kind | null {
  const by = new Map<string, Own>();
  for (const k of ["lessons", "work"] as const) for (const c of calsOf(k, cals)) by.set(c.id, k);
  const main = cals.find((c) => c.primary)?.id;
  // All in a calendar called Birthdays is one, also a name without its star: no other list has that calendar.
  const births = new Set(cals.filter((c) => /^birthdays$/i.test(c.name)).map((c) => c.id));
  return (e) => {
    const m = mark(e.title);
    if (births.has(e.calendar_id)) return "birthdays";
    if (m.kind !== "event") return m.kind === "birthday" ? "birthdays" : "periods";
    return by.get(e.calendar_id) ?? (e.calendar_id === main ? (["work", "lessons"] as const).find((k) => SAYS[k].test(m.name)) : null) ?? null;
  };
}

/** The name of a kind: its calendar's own, such as "Uni", when it is made of one. The main calendar is no kind as a whole. */
export function kindName(k: Kind, cals: Cal[], name: string): string {
  const all = calsOf(k, cals).filter((c) => !c.primary);
  return all.length === 1 ? all[0].name : name;
}

/** The tag that a new event most likely has, by its name: the one of an event with this name, the one that is named in it, else the one for
 *  lectures or for shifts. The same as `tag_for` in calendar/own.rs, for what is added in words. "" when nothing says it. */
export function tagFor(title: string, cals: Cal[], events: Pick<Event, "calendar_id" | "title">[] = []): string {
  const split = (s: string): string[] => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().match(/[\p{L}\p{N}]+/gu) ?? [];
  const want = split(title), all = want.join(" ");
  if (!all) return "";
  const same = events.find((e) => cals.some((c) => c.id === e.calendar_id) && split(e.title).join(" ") === all);
  const said = (["lessons", "work"] as const).find((k) => (k === "lessons" ? /\b(lectures?|seminar|tutorial|lesson)\b/ : /\b(shifts?|rota)\b/).test(all));
  return same?.calendar_id ?? cals.find((c) => { const n = split(c.name); return n.length && n.every((w) => want.includes(w)); })?.id ?? (said && calsOf(said, cals)[0]?.id) ?? "";
}

const day = (d: Date, now: Date) => {
  const n = daysBetween(now, d);
  return n === 0 ? "today" : n === 1 ? "tomorrow" : fmtDate(d, { weekday: "short", day: "numeric", month: "short", ...(Math.abs(n) > 330 && { year: "numeric" }) }).replace(",", "");
};
const clock = (d: Date) => toHHMM(d.getHours() * 60 + d.getMinutes());

/** The words of one line in the list of Details: its day at the left, what else there is to say beside the name, how far off it is at the right. */
export type Words = { date: string; more: string; left: string };
const dated = (d: Date, month?: "short") => fmtDate(d, { weekday: "short", day: "numeric", month }).replace(",", ""); // the head over a line names its month
const far = (n: number) => (n > 1 ? `In ${n} days` : n === 1 ? "Tomorrow" : n === 0 ? "Today" : n === -1 ? "1 day late" : `${-n} days late`);

/** `to` of whole days is the day after the last. */
export function lineWords(from: Date, to: Date, whole: boolean, now: Date): Words {
  const long = daysBetween(from, to), left = daysBetween(now, to);
  if (from > now) return { date: dated(from), more: !whole ? clock(from) : long > 1 ? `to ${dated(addDays(to, -1), "short")} · ${long} days` : "", left: far(daysBetween(now, from)) };
  if (!whole) return { date: "Now", more: `until ${left ? `${day(to, now)} ` : ""}${clock(to)}`, left: "" };
  if (left < 2) return { date: "Now", more: long < 2 ? "all day" : "until today", left: "" };
  return { date: "Now", more: `until ${day(addDays(to, -1), now)}`, left: `${left} days left` };
}

/** A to-do, by its date and its time of the day. One that waits since an earlier day says how late it is. */
export function dueWords(date: string, s: number | null, now: Date): Words {
  const d = parseTime(date, true);
  return { date: dated(d), more: s === null ? "" : toHHMM(s), left: far(daysBetween(now, d)) };
}

type Placed = { name: string; from: Date; now: boolean };
/** What is on now stands first, the rest by its date. */
export const inOrder = <R extends Placed>(rows: R[]): R[] => rows.toSorted((a, b) => Number(b.now) - Number(a.now) || +a.from - +b.from || a.name.localeCompare(b.name));

/** The ordered lines under a head for each month. What is on now needs no head. */
export function months<R extends Placed>(rows: R[], now: Date): { name: string; rows: R[] }[] {
  const by = Map.groupBy(rows, (r) => (r.now ? "" : fmtDate(r.from, { month: "long", ...(r.from.getFullYear() !== now.getFullYear() && { year: "numeric" }) })));
  return [...by].map(([name, rows]) => ({ name, rows }));
}

/** `now`: it is on. A repeat says in `more` on which days of the week it comes. */
export type Line<E> = Placed & Words & { key: string; ev: E };

/** One line for each event that is on or still to come, a repeat with its next day only and the days of the week when it comes each week. What is on now stands first. */
export function linesOf<E extends Event>(events: E[], now: Date): Line<E>[] {
  const groups = new Map<string, { ev: E; from: Date; to: Date }[]>();
  for (const ev of events) {
    const from = parseTime(ev.start, ev.all_day), end = parseTime(ev.end, ev.all_day), to = ev.all_day && end <= from ? addDays(from, 1) : end;
    if (to <= now) continue;
    const key = ev.recurring_id || (ev.calendar_id === "people" ? ev.title : ev.id); // two single events with one name are two lines, a birthday is one line and not one a year
    groups.set(key, [...(groups.get(key) ?? []), { ev, from, to }]);
  }
  return inOrder([...groups].map(([key, all]) => {
    const { ev, from, to } = all.reduce((a, b) => (b.from < a.from ? b : a)), words = lineWords(from, to, ev.all_day, now), days = weekdays(all.map((x) => x.from));
    return { key, name: mark(ev.title).name || "No name", ev, from, now: from <= now, ...words, more: [words.more, days].filter(Boolean).join(" · ") };
  }));
}

function weekdays(all: Date[]): string {
  // Each day must come again after 7 days, or the days of the week say nothing: a monthly one, or one every 10 days.
  const at = new Set(all.map((d) => ymd(d))), end = Math.max(...all.map(Number));
  const weekly = all.filter((d) => +addDays(d, 7) <= end), on = [...new Set(all.map((d) => (d.getDay() + 6) % 7))].sort();
  if (!weekly.length || weekly.filter((d) => at.has(ymd(addDays(d, 7)))).length * 2 <= weekly.length) return ""; // a pause or a day that was taken out is no other rule
  return on.length === 7 ? "every day" : "repeats " + on.map((n) => fmtDate(new Date(2024, 0, 1 + n), { weekday: "short" })).join(", "); // 1 January 2024 was a Monday
}
