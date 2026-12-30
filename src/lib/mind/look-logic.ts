// What an earlier day was, put together from the files of the app. No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { parse, plus, ymd } from "../plan-logic.ts";
// @ts-expect-error same
import { DAWN, daysOf, mark, once, timesOn } from "../calendar-time.ts";
// @ts-expect-error same
import { takenOn } from "../overview/morning-logic.ts";

/** Today is for writing. A late evening still belongs to its day, so the day before stays open until the morning begins. */
export const writable = (date: string, now: Date) => date >= ymd(now) || (now.getHours() < DAWN && date === plus(ymd(now), -1));

type Ev = { id: string; calendar_id: string; title: string; start: string; end: string; all_day: boolean };
type Photo = { name: string; game: string; mtime: number; path: string; thumb: string };
export type Look = { top: string[]; done: string[] | null; cooked: string[] };
export type Got<P extends Photo = Photo> = {
  look: Look | null; habits: string[]; events: Ev[]; photos: P[];
  tasks: { text: string; done: boolean; date: string | null }[];
  focus: { date: string; minutes: number; what: string }[];
  gym: { date: string; routine: string; exercises: { name: string; sets: unknown[] }[] }[];
};

const low = (t: string) => t.trim().toLowerCase();
const each = (all: string[]) => { const seen = new Set<string>(); return all.map((t) => t.trim()).filter((t) => t && !seen.has(low(t)) && seen.add(low(t))); };

/** All there was on `date`, each thing once. What is empty stays empty: the page shows no card for it. */
export function pieces<P extends Photo>(date: string, g: Got<P>) {
  const day = parse(date), next = parse(plus(date, 1));
  // A day from before the app wrote its ticks down: what was planned for it and has a tick is the best that is known.
  const done = each([...(g.look?.top ?? []), ...(g.look?.done ?? g.tasks.filter((t) => t.done && t.date === date).map((t) => t.text))]);
  const spent = new Map<string, number>();
  for (const f of g.focus) if (f.date === date && f.minutes > 0) spent.set(f.what.trim(), (spent.get(f.what.trim()) ?? 0) + f.minutes);
  const events = once(g.events).filter((e: Ev) => mark(e.title).kind !== "period" && daysOf(e)[0] < next && daysOf(e)[1] > day)
    .sort((a: Ev, b: Ev) => Number(b.all_day) - Number(a.all_day) || Date.parse(a.start) - Date.parse(b.start))
    .map((e: Ev) => ({ id: `${e.calendar_id} ${e.id}`, title: mark(e.title).name as string, time: e.all_day ? "All day" : timesOn(e, day).short as string }));
  const photos = g.photos.filter((p) => !/[\\/]_private[\\/]/i.test(p.path) && takenOn(p) === date).sort((a, b) => a.mtime - b.mtime);
  return {
    done, cooked: each(g.look?.cooked ?? []), habits: each(g.habits), events,
    focus: { minutes: [...spent.values()].reduce((a, m) => a + m, 0), parts: [...spent].map(([what, minutes]) => ({ what, minutes })).sort((a, b) => b.minutes - a.minutes) },
    gym: g.gym.filter((s) => s.date === date).map((s) => ({
      name: s.routine || "A free session", exercises: s.exercises.map((e) => e.name), sets: s.exercises.reduce((n, e) => n + e.sets.length, 0),
    })),
    photos: { n: photos.length, shown: spread(photos.filter((p) => p.thumb), 6) },
  };
}
export type Pieces = ReturnType<typeof pieces>;

/** `most` of them, from the whole day and not only from its start. */
export const spread = <T>(all: T[], most: number): T[] => (all.length <= most ? all : Array.from({ length: most }, (_, i) => all[Math.round((i * (all.length - 1)) / (most - 1))]));

export const nothing = (p: Pieces) => !p.done.length && !p.cooked.length && !p.habits.length && !p.events.length && !p.focus.minutes && !p.gym.length && !p.photos.n;

/** The words as paragraphs, with a line of a list by itself. */
export const paragraphs = (text: string) => text.split("\n").map((l) => l.trim()).filter(Boolean)
  .map((l) => { const m = l.match(/^[-*+]\s+(.*)$/); return m ? { text: m[1], item: true } : { text: l, item: false }; });

/** Where letter `n` of the line `i` that `paragraphs` gave stands in the text, so the cursor goes to the word that was pressed. */
export function placeIn(text: string, i: number, n: number) {
  let at = 0;
  for (const raw of text.split("\n")) {
    const l = raw.trim();
    if (l && !i--) { const words = l.replace(/^[-*+]\s+/, ""); return at + raw.indexOf(l) + l.length - words.length + Math.min(n, words.length); }
    at += raw.length + 1;
  }
  return text.length;
}

/** Which page of the book of its year a day is. */
export const pageOf = (date: string) => Math.round((parse(date).getTime() - parse(`${date.slice(0, 4)}-01-01`).getTime()) / 864e5) + 1;
