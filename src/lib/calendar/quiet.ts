// Quiet periods: a holiday, a trip from Travel, and the user's own stretches of days. They lie as a calm band across
// their days and are never drawn as all-day events. Each stands once, also when the calendar and Travel both know it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { addDays, barsIn, daysBetween, daysOf, isLong, mark, midnight, runs, tone, type Run, type Timed } from "../calendar-time.ts";

export type Trip = { file: string; name: string; from: string; to: string };
type Ev = Timed & { id: string; title: string; recurring_id?: string };
/** `to` is the day after the last. `events` are the calendar's events that say the same; the first one opens from the name. */
export type Quiet<T> = { key: string; name: string; kind: "holiday" | "trip" | "period"; from: Date; to: Date; tone: string; events: T[]; trip?: string };

const day = (s: string) => { const [y, m, d] = s.split("-").map(Number); return new Date(y, m - 1, d); };

/** Easter Sunday of a year, by the Gregorian rule (Meeus, Jones and Butcher). */
export function easter(y: number): Date {
  const a = y % 19, b = Math.floor(y / 100), c = y % 100;
  const h = (19 * a + b - Math.floor(b / 4) - Math.floor((b - Math.floor((b + 8) / 25) + 1) / 3) + 15) % 30;
  const l = (32 + 2 * (b % 4) + 2 * Math.floor(c / 4) - h - (c % 4)) % 7;
  const m = Math.floor((a + 11 * h + 22 * l) / 451), n = h + l - 7 * m + 114;
  return new Date(y, Math.floor(n / 31) - 1, (n % 31) + 1);
}

// The words that say a holiday. A stretch of the user's own with one of them, such as "Christmas holiday", takes the holiday's place.
const HOLIDAYS = [
  { name: "Christmas", word: /\b(christmas|xmas|natal)\b/i, days: (y: number) => [new Date(y, 11, 24), new Date(y, 11, 27)] },
  { name: "New Year", word: /\b(new year'?s?|ano novo|r[eé]veillon)\b/i, days: (y: number) => [new Date(y, 11, 31), new Date(y + 1, 0, 2)] },
  { name: "Carnival", word: /\b(carnival|carnaval)\b/i, days: (y: number) => [addDays(easter(y), -50), addDays(easter(y), -46)] },
  { name: "Easter", word: /\b(easter|p[aá]scoa)\b/i, days: (y: number) => [addDays(easter(y), -2), addDays(easter(y), 2)] },
] as const;
// One-day events of a holiday calendar that say only the holiday. "Christmas dinner" is an event and stays one.
const SAYS_ONLY = /^(christmas|xmas|christmas (eve|day|bank holiday)|boxing day|boxing day bank holiday|natal|v[eé]spera de natal|dia de natal|new year'?s?( (eve|day))?|new year'?s day bank holiday|ano novo|v[eé]spera de ano novo|r[eé]veillon|carnival|carnaval|good friday|easter|easter (sunday|monday|saturday)|sexta-feira santa|p[aá]scoa|domingo de p[aá]scoa)$/i;

type Days = { from: Date; to: Date };
const overlap = (a: Days, b: Days) => a.from < b.to && b.from < a.to;

/** The holidays that touch the days from `from` to `to` (the day after the last). */
export function holidays(from: Date, to: Date): Quiet<never>[] {
  const out: Quiet<never>[] = [];
  for (let y = from.getFullYear() - 1; y <= to.getFullYear(); y++)
    for (const h of HOLIDAYS) {
      const [a, b] = h.days(y);
      if (a < to && b > from) out.push({ key: `h:${h.name}:${y}`, name: h.name, kind: "holiday", from: a, to: b, tone: "var(--gold)", events: [] });
    }
  return out.sort((a, b) => +a.from - +b.from);
}

/** A run of days that is a stretch, not an event: a "-" title, or an all-day thing over more than one day. A birthday, a night shift, a
 *  repeat with a clock time, and a "-" title with a clock time on one day stay what they are. */
export const isStretch = (r: Run<Ev>) => (r.kind === "period" && (!r.timed || daysBetween(r.from, r.to) > 1)) || (r.kind === "event" && r.band && !r.timed);

const words = (s: string) => s.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean).join(" ");
const holds = (long: string, short: string) => !!short && ` ${words(long)} `.includes(` ${words(short)} `);

/**
 * Every quiet period that touches the days from `from` to `to`, the first to start first, and `taken`: the ids of the events
 * that are said by one, so no view draws them again.
 */
export function quietIn<T extends Ev>(events: T[], trips: Trip[], from: Date, to: Date): { quiet: Quiet<T>[]; taken: Set<string> } {
  const out: Quiet<T>[] = [];
  const own = runs(events).filter(isStretch).map((r): Quiet<T> => ({ key: r.key, name: r.name, kind: "period", from: r.from, to: r.to, tone: tone(r.name, "period"), events: r.events }));
  for (const t of trips) {
    if (!/^\d{4}-\d\d-\d\d$/.test(t.from)) continue;
    const last = /^\d{4}-\d\d-\d\d$/.test(t.to) && t.to >= t.from ? t.to : t.from;
    const q: Quiet<T> = { key: `trip:${t.file}`, name: t.name, kind: "trip", from: day(t.from), to: addDays(day(last), 1), tone: "var(--ring-6)", events: [], trip: t.file };
    // "Trip to Porto" in the calendar is the trip Porto of Travel: one band, over the days of both.
    for (const r of own.filter((r) => overlap(r, q) && (holds(r.name, q.name) || holds(q.name, r.name)))) {
      q.events.push(...r.events);
      if (r.from < q.from) q.from = r.from;
      if (r.to > q.to) q.to = r.to;
      own.splice(own.indexOf(r), 1);
    }
    out.push(q);
  }
  out.push(...own);
  // The holidays last: one that a stretch or a trip already names is left out, else it takes the events that say only its name.
  const said = events.filter((e) => e.all_day && SAYS_ONLY.test(mark(e.title).name) && mark(e.title).kind === "event");
  for (const h of holidays(from, to) as Quiet<T>[]) {
    const word = HOLIDAYS.find((x) => x.name === h.name)!.word;
    const day1 = said.filter((e) => { const [a, b] = daysOf(e); return a >= h.from && b <= h.to; });
    const place = out.find((q) => overlap(q, h) && word.test(q.name));
    if (place) { place.events.push(...day1.filter((e) => !place.events.includes(e))); continue; }
    h.events.push(...day1);
    out.push(h);
  }
  const quiet = out.filter((q) => q.from < to && q.to > from).sort((a, b) => +a.from - +b.from || +b.to - +a.to);
  // Hours stay hours: a "-" title that comes each evening gives the band, and its evenings stand in the day too.
  return { quiet, taken: new Set(out.flatMap((q) => q.events.filter((e) => e.all_day || isLong(e)).map((e) => e.id))) };
}

/** The periods over one day, the shortest first: the day takes the colour of the first. */
export const quietOn = <Q extends Days>(quiet: Q[], d: Date): Q[] =>
  quiet.filter((q) => q.from <= d && q.to > d).sort((a, b) => +a.to - +a.from - (+b.to - +b.from));

/** The bands over `n` days from `from`, each with its line for the name, as `barsIn`. */
export const bandsIn = <Q extends Days>(quiet: Q[], from: Date, n: number) => barsIn(quiet, from, n);

/** "Day 2 of 3", or "One day". */
export function dayOf(q: Days, d: Date): string {
  const all = daysBetween(q.from, q.to);
  return all > 1 ? `Day ${daysBetween(q.from, midnight(d)) + 1} of ${all}` : "One day";
}

/** A period's name as it is typed, without the marks that a title starts with. */
export const periodName = (typed: string) => typed.replace(/^[-*\s]+/, "").trim();
/** The title a period is saved with: the "-" says it is one. An old one with no dash keeps none while it lasts longer than a day. */
export const periodTitle = (typed: string, days: number, old = "-") => `${old.trim().startsWith("-") || days < 2 ? "-" : ""}${periodName(typed)}`;
