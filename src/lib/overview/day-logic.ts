// What Overview decides about a day: what is left from yesterday, what was done, days away, moved to-dos.
// No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { between, hm } from "../plan-logic.ts";

type Line = { text: string; done: boolean };
const low = (s: string) => s.trim().toLowerCase();

/** The Top 3 lines of yesterday that are open, not in today's list and not answered yet. */
export const leftFrom = (yesterday: Line[], today: Line[], answered: string[]) =>
  yesterday.filter((t) => !t.done && t.text.trim() && !today.some((x) => low(x.text) === low(t.text)) && !answered.some((x) => low(x) === low(t.text))).map((t) => t.text);

// ---- Days away ----

const AWAY = 3;
export type Seen = { last: string; back: string };
/** Overview is open today. `back` is the day the user came back after 3 days or more; the shelf is offered on that day. */
export const visit = (was: Seen, today: string): Seen => ({ last: today, back: was.last && between(was.last, today) >= AWAY ? today : was.back });

// ---- A to-do that moves and moves ----

export type Moves = Record<string, number>;
export const THRICE = 3;
/** Counts a to-do that goes to a later day. New words keep the count; no date, or an earlier one, ends it. */
export function moved(all: Moves, was: { text: string; date: string | null }, text: string, to: string): Moves {
  const { [low(was.text)]: n = 0, ...rest } = all;
  if (!to || !was.date || to < was.date) return rest;
  return Object.fromEntries([...Object.entries(rest), ...(to > was.date || n ? [[low(text), n + (to > was.date ? 1 : 0)]] : [])].slice(-200));
}
export const movedTimes = (all: Moves, text: string) => all[low(text)] ?? 0;

// ---- What was done today ----

export type Ticked = { date: string; texts: string[] };
/** The to-dos ticked today, whatever their own date says: the files keep no day for a tick. */
export function noteTick(was: Ticked | null, today: string, text: string, done: boolean): Ticked {
  const rest = was?.date === today ? was.texts.filter((t) => low(t) !== low(text)) : [];
  return { date: today, texts: done ? [...rest, text] : rest };
}

export type Done = {
  today: string; top: Line[]; tasks: (Line & { date: string | null })[]; ticked: Ticked | null; habits: string[];
  gym: { date: string; routine: string }[]; focus: { date: string; minutes: number; what: string }[]; jobs: { name: string; last: string | null }[];
};
/** One quiet list of all that was done today, each thing once. */
export function did(o: Done): string[] {
  const open = new Set([...o.top, ...o.tasks.filter((t) => t.date === o.today)].filter((t) => !t.done).map((t) => low(t.text)));
  const spent = new Map<string, number>();
  for (const f of o.focus) if (f.date === o.today && f.minutes) spent.set(f.what.trim(), (spent.get(f.what.trim()) ?? 0) + f.minutes);
  const all = [
    ...[...o.top, ...o.tasks.filter((t) => t.date === o.today)].filter((t) => t.done).map((t) => t.text),
    ...(o.ticked?.date === o.today ? o.ticked.texts.filter((t) => !open.has(low(t))) : []),
    ...o.gym.filter((g) => g.date === o.today).map((g) => `Gym: ${g.routine || "a free session"}`),
    ...o.jobs.filter((j) => j.last === o.today).map((j) => j.name),
    ...[...spent].map(([what, m]) => (what ? `${hm(m)} on ${what}` : `${hm(m)} of focus`)),
    ...o.habits,
  ];
  const seen = new Set<string>();
  return all.filter((t) => t.trim() && !seen.has(low(t)) && seen.add(low(t)));
}

// ---- The evening ----

/** From here on Overview is about what is still open and how tomorrow starts. */
export const NIGHT = 20;
export type Open = { kind: "top" | "todo" | "habit"; text: string; done: boolean; key?: string };
/** What is still open today, each thing once: the Top 3, the to-dos of today, the habits. `keep` names what was ticked a moment ago: it stays. */
export function stillOpen(o: { today: string; top: Line[]; tasks: (Line & { date: string | null; key: string })[]; habits: string[]; ticked: string[]; keep: string[] }): Open[] {
  const did = new Set(o.ticked.map(low)), keep = new Set(o.keep.map(low)), seen = new Set<string>();
  const all: Open[] = [
    ...o.top.map((t) => ({ kind: "top" as const, text: t.text, done: t.done })),
    ...o.tasks.filter((t) => t.date === o.today).map((t) => ({ kind: "todo" as const, text: t.text, done: t.done, key: t.key })),
    ...o.habits.map((h) => ({ kind: "habit" as const, text: h, done: did.has(low(h)) })),
  ];
  return all.filter((x) => x.text.trim() && !seen.has(low(x.text)) && seen.add(low(x.text))).filter((x) => !x.done || keep.has(low(x.text)));
}
