// The weekly recap's counting. No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { plus, parse, ymd, hm, type Ticks } from "../plan-logic.ts";
// @ts-expect-error same
import { flow, money, type Tx } from "../money/money-logic.ts";
// @ts-expect-error same
import { daysOf, mark } from "../calendar-time.ts";
// @ts-expect-error same
import { sundayOf } from "./mind-logic.ts";

/** The week the recap opens on: this one, but last week's until Monday noon. */
export const recapSunday = (now: Date) => sundayOf(now.getDay() === 1 && now.getHours() < 12 ? plus(ymd(now), -1) : ymd(now));

/** From Saturday 18:00 to Monday 12:00, when the Journal page links to the recap. */
export const recapOpen = (now: Date) => {
  const d = now.getDay(), h = now.getHours();
  return d === 0 || (d === 6 && h >= 18) || (d === 1 && h < 12);
};

type Done = { text: string; done: boolean; date: string | null };
export type Data = {
  sessions: { date: string }[];
  ticks: Ticks;
  todos: Done[];
  /** The Top 3 of each day of the week. */
  tops: { text: string; done: boolean; date?: string }[];
  /** What was ticked on each day, from the day's own file. A day without such a list is not here. */
  logs?: { date: string; done: string[] }[];
  steps: Done[];
  focus: { date: string; minutes: number }[];
  journal: { date: string; words: number }[];
  txs: Tx[];
  watched: { tag: string; date: string | null; title?: string }[];
  read: { date: string | null; title?: string }[];
  played: { date: string | null; title?: string }[];
  people: { name: string; seen: string }[];
};

export type Fact = { key: string; value: string; label: string; line: string };

const DAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

/** The day that held the most, "" when two are level. */
export function mostOn(days: string[]) {
  const n = new Map<string, number>();
  for (const d of days) n.set(d, (n.get(d) ?? 0) + 1);
  const [a, b] = [...n].sort((x, y) => y[1] - x[1]);
  return !a || a[1] === b?.[1] ? "" : `${b ? "Most" : "All"} on ${DAYS[parse(a[0]).getDay()]}`;
}

/** This week beside the one before it: "2 fewer than the week before". */
export function beside(now: number, then: number, says: (n: number) => string = String, less = "fewer") {
  return !then ? "None the week before" : now === then ? `As ${less === "less" ? "much" : "many"} as the week before` : `${says(Math.abs(now - then))} ${now > then ? "more" : less} than the week before`;
}

/** Up to two names: "Sam and Mum", "Sam, Mum and 3 more". */
export function names(l: (string | undefined)[]) {
  const all = [...new Set(l.map((x) => x?.trim() ?? "").filter(Boolean))];
  return all.length > 2 ? `${all[0]}, ${all[1]} and ${all.length - 2} more` : all.join(" and ");
}

/** What the week from Monday to `sunday` holds, best first. A fact with nothing in it is left out. */
export function facts(d: Data, sunday: string): Fact[] {
  const mon = plus(sunday, -6);
  const inWeek = (x: string | null) => !!x && x >= mon && x <= sunday;
  const old = (x: string | null) => !!x && x >= plus(mon, -7) && x < mon; // the week before
  const mine = <T extends { date: string | null }>(l: T[]) => l.filter((x) => inWeek(x.date));
  const dates = (l: { date?: string | null }[]) => l.flatMap((x) => x.date ?? []);
  // A tick stands under the day it was made. Older days wrote none down: there the line's own date places it.
  const low = (t: string) => t.trim().toLowerCase(), logs = mine(d.logs ?? []), told = new Set(logs.map((l) => l.date)), stepNames = new Set(d.steps.map((s) => low(s.text)));
  const logged = logs.flatMap((l) => l.done.map((text) => ({ text, date: l.date as string | null })));
  const own = (l: Done[]) => mine(l.filter((t) => t.done && !told.has(t.date ?? "")));
  const did = [...own(d.todos), ...logged.filter((t) => !stepNames.has(low(t.text))), ...d.tops.filter((t) => t.done)].filter((t) => t.text.trim());
  const todos = new Map(did.map((t) => [low(t.text), t]));
  // shortcut: people.md keeps only the last time seen, so an old week loses someone seen again since.
  const seen = d.people.filter((p) => inWeek(p.seen)).map((p) => p.name);
  const films = mine(d.watched.filter((w) => w.tag === "movie")), shows = mine(d.watched.filter((w) => w.tag !== "movie"));
  const money_ = flow(d.txs.filter((t) => inWeek(t.date)));
  const out: (Fact & { score: number })[] = [];
  // `good` is a good week's worth; the score says how near the week came, so the best facts lead.
  const add = (key: string, n: number, good: number, one: string, many: string, line: string, value = String(n)) => {
    if (n > 0) out.push({ key, value, label: n === 1 ? one : many, line, score: n / good });
  };
  const ticked = (of: (day: string) => boolean) => Object.entries(d.ticks).flatMap(([day, l]) => (of(day) ? l.map(() => day) : []));
  const minutes = (of: (day: string) => boolean) => d.focus.filter((s) => of(s.date)).reduce((a, s) => a + s.minutes, 0);
  const workouts = mine(d.sessions), habits = ticked(inWeek), focus = minutes(inWeek), steps = [...own(d.steps), ...logged.filter((t) => stepNames.has(low(t.text)))];
  const wrote = d.journal.filter((j) => inWeek(j.date) && j.words), words = wrote.reduce((a, j) => a + j.words, 0);
  // Under each number stands a fact that the number does not say: beside last week, which day, which one.
  add("workouts", workouts.length, 3, "workout", "workouts", beside(workouts.length, d.sessions.filter((x) => old(x.date)).length));
  add("habits", habits.length, 18, "habit kept", "habits kept", mostOn(habits) || beside(habits.length, ticked(old).length));
  add("todos", todos.size, 10, "to-do done", "to-dos done", mostOn(dates([...todos.values()])) || names(did.map((t) => t.text)));
  add("steps", steps.length, 3, "goal step done", "goal steps done", names(steps.map((s) => s.text)));
  add("focus", focus, 300, "of focus", "of focus", beside(focus, minutes(old), hm, "less"), hm(focus));
  add("words", words, 500, "word written", "words written", `On ${wrote.length} of 7 days`, words.toLocaleString("en-GB"));
  add("people", seen.length, 3, "person seen", "people seen", names(seen));
  add("films", films.length, 2, "film watched", "films watched", names(films.map((x) => x.title)));
  add("shows", shows.length, 2, "series finished", "series finished", names(shows.map((x) => x.title)));
  add("read", mine(d.read).length, 1, "story read", "stories read", names(mine(d.read).map((x) => x.title)));
  add("games", mine(d.played).length, 1, "game finished", "games finished", names(mine(d.played).map((x) => x.title)));
  // Money is told, never ranked: it is not a score.
  if (money_.moneyIn) out.push({ key: "in", value: money(money_.moneyIn), label: "came in", line: "", score: 0 });
  const spent = money_.out - money_.refunds;
  if (spent > 0) out.push({ key: "out", value: money(spent), label: "went out", line: "", score: 0 });
  return out.sort((a, b) => b.score - a.score).map(({ score: _, ...f }) => f);
}

/** The three large numbers and the small rest. Money never leads. */
export function split(all: Fact[]) {
  const big = all.filter((f) => f.key !== "in" && f.key !== "out").slice(0, 3);
  return { big, small: all.filter((f) => !big.includes(f)) };
}

type Ev = { title: string; start: string; end: string; all_day: boolean };

/** The first events of the week after `sunday` and every birthday in it, soonest first. One that began before it is not new. */
export function nextEvents<T extends Ev>(events: T[], sunday: string, max = 3) {
  let others = 0;
  return events.map((e) => ({ ...e, day: ymd(daysOf(e)[0]) as string }))
    .filter((e) => e.day > sunday && e.day <= plus(sunday, 7))
    .sort((a, b) => a.day.localeCompare(b.day) || Number(b.all_day) - Number(a.all_day) || Date.parse(a.start) - Date.parse(b.start))
    .filter((e) => mark(e.title).kind === "birthday" || others++ < max);
}

/** The week's bounds for reading the calendar: local midnights, so a clock change keeps the days. */
export const nextRange = (sunday: string) => ({ from: parse(plus(sunday, 1)).toISOString(), to: parse(plus(sunday, 8)).toISOString() });

/** One photo of the week: the middle one in time, so it is from the thick of it. Only ones with a preview ready. */
export function weekPhoto<T extends { mtime: number; thumb: string }>(clips: T[], sunday: string): T | null {
  const from = parse(plus(sunday, -6)).getTime(), to = parse(plus(sunday, 1)).getTime();
  const l = clips.filter((c) => c.thumb && c.mtime >= from && c.mtime < to).sort((a, b) => a.mtime - b.mtime);
  return l[Math.floor(l.length / 2)] ?? null;
}
