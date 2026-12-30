// Pure date maths for birthdays and Travel. No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { mark, ymd, addDays, parseTime } from "../calendar-time.ts";

// Whole days from a to b, as in plan-logic.ts, copied because a node test cannot import it without a `.ts` path that svelte-check refuses.
const day = (s: string) => { const [y, m, d] = s.split("-").map(Number); return new Date(y, m - 1, d).getTime(); };
const between = (a: string, b: string) => Math.round((day(b) - day(a)) / 864e5);

// ---- Birthdays ----

export type Upcoming = { name: string; date: string; turning: number | null; days: number };

const leap = (y: number) => (y % 4 === 0 && y % 100 !== 0) || y % 400 === 0;
const pad = (n: number) => String(n).padStart(2, "0");

/** The next time `born` ("1965-12-28" or "12-28") comes round, today counts. 29 Feb falls on 28 Feb in other years. */
export function nextBirthday(born: string, today: string): Upcoming | null {
  const m = /^(?:(\d{4})-)?(\d{2})-(\d{2})$/.exec(born);
  if (!m) return null;
  const [year, mo, d] = [m[1] ? +m[1] : null, +m[2], +m[3]];
  const on = (y: number) => `${y}-${pad(mo)}-${pad(mo === 2 && d === 29 && !leap(y) ? 28 : d)}`;
  let y = +today.slice(0, 4);
  if (on(y) < today) y++;
  return { name: "", date: on(y), turning: year === null ? null : y - year, days: between(today, on(y)) };
}

/** Birthdays of the people in people.md, soonest first. `who` is the person as given. */
export function upcomingBirthdays<P extends { name: string; born: string }>(people: P[], today: string, within = 365): (Upcoming & { who: P })[] {
  const out: (Upcoming & { who: P })[] = [];
  for (const p of people) {
    const b = p.born ? nextBirthday(p.born, today) : null;
    if (b && b.days <= within) out.push({ ...b, name: p.name, who: p });
  }
  return out.sort((a, b) => a.days - b.days || a.name.localeCompare(b.name));
}

/** A birthday of people.md as an all-day `*Name` event of no real calendar, so every view draws it as a birthday. */
export type BirthdayEvent = { id: string; calendar_id: "people"; title: string; start: string; end: string; all_day: true; location: string; turning: number | null };

/** The calendar's events with the birthdays of people.md, of the years `y0` to `y1`. Once one is there, the `*Name` events of the calendar are left out. */
export function withBirthdays<E extends { title: string }>(events: E[], people: { name: string; born: string }[], y0: number, y1: number): (E | BirthdayEvent)[] {
  const named = new Set<string>(); // two people with one name are two birthdays
  const born = people.filter((p) => p.born).map((p, i) => { const as = named.has(p.name) ? `${p.name} ${i}` : p.name; named.add(p.name); return { ...p, as }; });
  const out: (E | BirthdayEvent)[] = events.filter((e) => !born.length || mark(e.title).kind !== "birthday");
  for (let y = y0; y <= y1; y++)
    for (const p of born) {
      const b = nextBirthday(p.born, `${y}-01-01`);
      if (!b || (b.turning !== null && b.turning < 1)) continue;
      out.push({ id: `bd:${p.as}:${y}`, calendar_id: "people", title: `*${p.name}`, start: b.date, end: ymd(addDays(parseTime(b.date, true), 1)), all_day: true, location: "", turning: b.turning });
    }
  return out;
}

/** How long ago, said once it is two weeks: ", 5 weeks ago". Only a fact, never a warning: some people live far away. */
export function sinceSeen(seen: string, today: string): string {
  const d = seen ? between(seen, today) : 0;
  if (d < 14) return "";
  const [n, w] = d < 91 ? [Math.floor(d / 7), "week"] : d < 730 ? [Math.round(d / 30.44), "month"] : [Math.floor((d + 1) / 365.25), "year"];
  return `, ${n} ${w}${n === 1 ? "" : "s"} ago`;
}

/** True when a line of people.md says no more than a name, a tag and a birthday, and there is no note and no gift idea. */
export const onlyBirthday = (p: { raw: string; relation: string; born: string; note: string; gifts?: unknown[] }) =>
  !p.note.trim() && !p.gifts?.length && p.raw.split("·").filter((s) => s.trim()).length <= 1 + (p.relation ? 1 : 0) + (p.born ? 1 : 0);

// ---- Travel ----

export type TripDates = { from: string; to: string };

export const isPast = (t: TripDates, today: string) => !!t.to && t.to < today;
/** Trips that have not started, with or without dates. */
export const upcomingTrips = <T extends TripDates>(trips: T[], today: string) => trips.filter((t) => !t.from || t.from > today);
/** The trip he is on: it has started and not ended. */
export const runningTrip = <T extends TripDates>(trips: T[], today: string) => trips.find((t) => t.from && t.from <= today && !isPast(t, today));

/** For a trip he is on: which day this is, of how many, and the days until the way home (0 on the last day). */
export function tripDays(t: TripDates, today: string) {
  const end = t.to || t.from;
  return { day: between(t.from, today) + 1, of: between(t.from, end) + 1, left: between(today, end) };
}

/** The way home is near: the last day of the trip and the one before it. Not on the first day, when the bag comes first. */
export const goingHome = (t: TripDates, today: string) => { const d = tripDays(t, today); return d.day > 1 && d.left < 2; };

/** Packed things that are not on the Bring back list yet. */
export function notOnList(packing: { text: string; done: boolean }[], back: { text: string }[]) {
  const have = new Set(back.map((b) => b.text.toLowerCase()));
  return [...new Set(packing.filter((p) => p.done).map((p) => p.text))].filter((t) => !have.has(t.toLowerCase()));
}

/** Days until the trip starts, 0 on the first day, null while it is under way or has no dates. */
export function countdown(t: TripDates, today: string) {
  if (!t.from) return null;
  const n = between(today, t.from);
  return n >= 0 ? n : null;
}

/** The first dated trip that has not started. The list comes sorted by start. */
export const nextTrip = <T extends TripDates>(trips: T[], today: string) => upcomingTrips(trips, today).find((t) => t.from);

export const packed = (items: { done: boolean }[]) => ({ done: items.filter((i) => i.done).length, of: items.length });

/** The packing list a new one can start from: of the last trip before this one, else of the first after it. */
export function lastList<T extends TripDates & { file: string; packing: unknown[] }>(trips: T[], me: T, today: string): T | undefined {
  const start = (t: T) => t.from || "9999", at = me.from || today;
  const all = trips.filter((t) => t.file !== me.file && t.packing.length).sort((a, b) => start(a).localeCompare(start(b)));
  return all.filter((t) => start(t) <= at).at(-1) ?? all[0];
}

// ---- The plan of a trip ----

/** Things to do by day, in their order. What has no day yet is the last group, with the day "". */
export function byDay<S extends { day: string }>(steps: S[]): { day: string; steps: S[] }[] {
  const out: { day: string; steps: S[] }[] = [];
  for (const s of steps) {
    const g = out.find((x) => x.day === s.day);
    if (g) g.steps.push(s); else out.push({ day: s.day, steps: [s] });
  }
  return out.sort((a, b) => (a.day ? 0 : 1) - (b.day ? 0 : 1) || a.day.localeCompare(b.day));
}

/** A place on Google Maps, with its town when that is known and not in the words already. */
export const mapsLink = (place: string, town = "") => `https://www.google.com/maps/search/?api=1&query=${encodeURIComponent([place.trim(), town.trim() && !place.toLowerCase().includes(town.trim().toLowerCase()) ? town.trim() : ""].filter(Boolean).join(", "))}`;

/** The town in the name of a trip: "Lisbon long weekend" is Lisbon. It is only a first guess, and he can type another. */
export function townIn(name: string): string {
  const small = /^(a|an|the|my|our|in|to|at|for|with|and|of|trip|holiday|holidays|weekend|week|weeks|long|short|city|break|visit|days?|christmas|easter|spring|summer|autumn|winter|january|february|march|april|may|june|july|august|september|october|november|december|\d+)$/i;
  const words = name.replace(/\bnew year(.?s)?\b/i, " ").split(/[\s,:]+/).filter(Boolean), from = words.findIndex((w) => !small.test(w));
  if (from < 0) return "";
  const rest = words.slice(from), to = rest.findIndex((w) => small.test(w) && !/^(de|do|da|of)$/i.test(w));
  return rest.slice(0, to < 0 ? rest.length : to).join(" ");
}

/** A clock time of a place as a moment for everybody: "2027-01-10T18:00" in "America/New_York" is 23:00Z. */
export function moment(local: string, zone: string): string {
  const at = new Date(`${local}:00Z`).getTime();
  const shift = (t: number) => { const p = Object.fromEntries(new Intl.DateTimeFormat("en-GB", { timeZone: zone, hourCycle: "h23", year: "numeric", month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit" }).formatToParts(t).map((x) => [x.type, x.value])); return Date.UTC(+p.year, +p.month - 1, +p.day, +p.hour, +p.minute) - t; };
  return new Date(at - shift(at - shift(at))).toISOString(); // twice: the first guess can lie on the other side of a change of the clocks
}

/** When a thing of the plan is in the calendar: an hour long when it has no end, and past midnight on the next day. */
export function times(s: { day: string; start: string; end: string }): { start: string; end: string } | null {
  if (!s.day || !s.start) return null;
  const min = (t: string) => +t.slice(0, 2) * 60 + +t.slice(3, 5), a = min(s.start);
  let b = s.end ? min(s.end) : a + 60;
  if (b <= a) b += 1440;
  const d = b >= 1440 ? ymd(addDays(parseTime(s.day, true), 1)) : s.day;
  return { start: `${s.day}T${s.start}`, end: `${d}T${pad(Math.floor((b % 1440) / 60))}:${pad(b % 60)}` };
}
