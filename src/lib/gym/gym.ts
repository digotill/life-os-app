// Gym data: the Markdown files in Life OS\gym, read and written by gym.rs.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtDate } from "../fmt.ts";
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { iso } from "$lib/today";
import { beats, isWarm, same, yearToo, type Kind } from "./live";
export { e1rm, same, target } from "./live";

export type Set = { kg: number; reps: number; /** held for so long, then reps is 0 */ secs?: number; kind?: Kind; pr?: boolean };
/** `superset` pairs it with the exercise that follows. */
export type Exercise = { name: string; sets: Set[]; superset?: boolean };
/** `n` is which workout of its day it is, 0 first. Saved without it, it is a new one beside the others. */
export type Session = { date: string; n?: number; routine: string; exercises: Exercise[] };
export type Planned = { name: string; target: string };
/** `when` is its days and time as typed, "Mon, Thu 18:00"; the calendar shows the plan there (calendar/gymdays.ts). */
export type Routine = { name: string; exercises: Planned[]; when?: string | null };

/** `mtime` is ms since 1970; pass it back as `since` and a save fails if routines.md changed after it. */
export type RoutineFile = { routines: Routine[]; mtime: number };
export const readRoutines = () => invoke<RoutineFile>("gym_routines");
export const saveRoutines = (routines: Routine[], since: number) => invoke<void>("gym_save_routines", { routines, since });
/** The days whose file would not open at the last read: their workouts are missing from the list. */
export let unreadDays: string[] = [];
export async function readSessions() {
  const all = await ask<Session[]>("gym_sessions"), whole = (s: Session) => s.exercises.length > 0;
  unreadDays = all.filter((s) => !whole(s)).map((s) => s.date);
  return all.filter(whole);
}
/** What Claude would change in the plan. An empty `old` adds an exercise, an empty `name` takes one out. */
export type Change = { workout: string; old: string; name: string; target: string; why: string };
export const review = (names: string[]) => invoke<{ note: string; changes: Change[] }>("gym_review", { names });
/** The plan with that change in it, or null when its workout or its exercise is not there any more. */
export function changed(routines: Routine[], c: Change): Routine[] | null {
  const r = routines.find((x) => same(x.name, c.workout)), at = r && c.old ? r.exercises.findIndex((p) => same(p.name, c.old)) : -1;
  if (!r || (c.old && at < 0)) return null;
  const exercises = [...r.exercises], now = { name: c.name || c.old, target: c.target || exercises[at]?.target || "3x8" };
  if (!c.old) exercises.push(now); else if (c.name) exercises[at] = now; else exercises.splice(at, 1);
  return routines.map((x) => (x === r ? { ...r, exercises } : x));
}
/** `was` is the workout as it was read; the save is refused when it changed since. */
export const saveSession = (session: Session, was?: Session) => invoke<void>("gym_save_session", { session, was });

/** Gives exercises other names, in the plan and in every workout. Returns the copy that `renameBack` takes back. */
export const rename = (all: { from: string; to: string }[]) => invoke<string>("gym_rename", { all });
export const renameBack = (kept: string) => invoke<void>("gym_rename_back", { kept });
/** The newest copy of the names before, "" when there is none. */
export const lastRenamed = () => invoke<string>("gym_renamed");
/** Each exercise by its name, and in how many workouts it was done. */
export function ownNames(routines: Routine[], sessions: Session[]) {
  const out = new Map<string, { name: string; n: number }>();
  const see = (name: string, n: number) => { const k = name.trim().toLowerCase(), o = out.get(k); if (o) o.n += n; else out.set(k, { name: name.trim(), n }); };
  for (const r of routines) for (const p of r.exercises) see(p.name, 0);
  for (const s of sessions) for (const name of new Set(s.exercises.map((e) => e.name.trim().toLowerCase()))) see(s.exercises.find((e) => same(e.name, name))!.name, 1);
  return [...out.values()];
}

/** Warm-ups count for nothing. */
export const setsVolume = (sets: Set[]) => sets.reduce((a, s) => a + (isWarm(s) ? 0 : s.kg * s.reps), 0);
export const volume = (s: Session) => s.exercises.reduce((a, e) => a + setsVolume(e.sets), 0);

export const kg = (n: number) => `${Math.round(n * 100) / 100}`;
export const bigKg = (n: number) => Math.round(n).toLocaleString("en-GB");

/** The Monday that starts the week of this date, as YYYY-MM-DD. */
export function monday(d: Date) {
  const m = new Date(d);
  m.setDate(d.getDate() - ((d.getDay() + 6) % 7));
  return iso(m);
}
export const day = (date: string) => new Date(date + "T12:00");

/** Weeks in a row with a session, counting back from this week (or last week, if none yet this week). */
export function streak(sessions: Session[], now = new Date()) {
  const weeks = new Set(sessions.map((s) => monday(day(s.date))));
  const d = new Date(now);
  if (!weeks.has(monday(d))) d.setDate(d.getDate() - 7);
  let n = 0;
  while (weeks.has(monday(d))) { n++; d.setDate(d.getDate() - 7); }
  return n;
}

/** The best estimated-max set for an exercise across sessions, or null. */
export function bestSet(sessions: Session[], name: string) {
  let best: Set | null = null;
  for (const s of sessions) for (const e of s.exercises) if (same(e.name, name))
    for (const x of e.sets) if (!isWarm(x) && (!best || beats(x, best) > 0)) best = x;
  return best;
}

/** The last time `name` was done, in this routine if it was ever done there: Pull A and Pull B row different weights.
    `nth` is which one of that name in the workout, 0 first: a heavy and a light bench keep their own weights. */
export function lastDone(sessions: Session[], name: string, routine = "", nth = 0) {
  const find = (s: Session) => { const all = s.exercises.filter((e) => same(e.name, name)); return all[Math.min(nth, all.length - 1)]; };
  const s = sessions.findLast((s) => routine && same(s.routine, routine) && find(s)) ?? sessions.findLast(find);
  return s ? { date: s.date, sets: find(s)!.sets } : null;
}

/** The next routine in routines.md order after the last one done, on the day 2 days after it, or today if that has passed. */
export function nextGym(sessions: Session[], routines: Routine[], now = new Date()) {
  if (!routines.length) return null;
  const last = sessions.findLast((s) => routines.some((r) => same(r.name, s.routine)));
  const i = last ? routines.findIndex((r) => same(r.name, last.routine)) : -1;
  const when = last ? new Date(Math.max(day(last.date).getTime() + 2 * 864e5, day(iso(now)).getTime())) : day(iso(now));
  return { routine: routines[(i + 1) % routines.length], date: iso(when) };
}

export const ago = (date: string, now = new Date()) => {
  const n = Math.round((day(iso(now)).getTime() - day(date).getTime()) / 864e5);
  return n === 0 ? "Today" : n === 1 ? "Yesterday" : n < 7 ? `${n} days ago` : fmtDate(day(date), yearToo(date, iso(now), { day: "numeric", month: "short" }));
};
