// Gym data: the Markdown files in Life OS\gym, read and written by gym.rs.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtDate } from "../fmt.ts";
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { iso } from "$lib/today";
import { e1rm, same, yearToo } from "./live";
export { e1rm, same, target } from "./live";

export type Set = { kg: number; reps: number; pr?: boolean };
export type Exercise = { name: string; sets: Set[] };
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
/** `was` is the workout as it was read; the save is refused when it changed since. */
export const saveSession = (session: Session, was?: Session) => invoke<void>("gym_save_session", { session, was });

export const setsVolume = (sets: Set[]) => sets.reduce((a, s) => a + s.kg * s.reps, 0);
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

/** Volume per week for the last `n` weeks, oldest first. */
export function weeklyVolume(sessions: Session[], n = 8, now = new Date()) {
  const weeks = Array.from({ length: n }, (_, i) => {
    const d = new Date(now);
    d.setDate(d.getDate() - (n - 1 - i) * 7);
    return { week: monday(d), value: 0 };
  });
  // Dates sort as text, so the last week that starts on or before a session is its week. What lies outside is skipped.
  const next = day(weeks[n - 1].week);
  next.setDate(next.getDate() + 7);
  const end = iso(next);
  for (const s of sessions) {
    const w = s.date >= weeks[0].week && s.date < end ? weeks.findLast((w) => w.week <= s.date) : undefined;
    if (w) w.value += volume(s);
  }
  return weeks;
}

/** The best estimated-max set for an exercise across sessions, or null. */
export function bestSet(sessions: Session[], name: string) {
  let best: Set | null = null;
  for (const s of sessions) for (const e of s.exercises) if (same(e.name, name))
    for (const x of e.sets) if (!best || e1rm(x) > e1rm(best) || (e1rm(x) === e1rm(best) && x.reps > best.reps)) best = x;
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
