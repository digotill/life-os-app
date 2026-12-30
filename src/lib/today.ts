// Today's data: the Markdown files in OneDrive\01_Personal\Life OS, read and written by notes.rs.
import { invoke } from "@tauri-apps/api/core";
import { offerBack } from "$lib/undo.svelte";
import { putIn } from "$lib/top-logic";
import { Saver, type Day } from "$lib/day-save";

export type Todo = { text: string; done: boolean };
export type Item = Todo & { id: number };
export type Goal = { name: string; done: number; target: number };

export const readDay = (date: string) => invoke<Day>("read_day", { date });
/** Refused when the file no longer holds `was`; gives the day as the file holds it now. Pages save through a `Saver` (day-save.ts). */
const writeDay = (date: string, day: Day, was: Day) => invoke<Day | null>("write_day", { date, day, was });
export const saverOf = (date: string, now: Day) => new Saver(date, now, { read: readDay, write: writeDay });
/** A line that left the Top 3, and its place there. */
export type Gone = { line: Todo; at: number; /** a to-do with the same words stays in the list */ due?: boolean };
/** Undo for it. It goes back into the file of its day, whatever page is open by then. */
export const offerTop = (date: string, { line, at, due }: Gone) => offerBack(due ? "Out of your three, still a to-do:" : "Deleted", line.text, async () => {
  const day = await readDay(date);
  await saverOf(date, day).save({ ...day, top: putIn(day.top, at, line) });
});
export const readGoals = () => invoke<Goal[]>("read_goals");
export const addGoal = (name: string, target: number) => invoke<void>("goals_add", { name, target });
/** No target: it did not change, and the file may have a newer one. */
export const setGoal = (old: string, name: string, target: number | null) => invoke<void>("goals_set", { old, name, target });
/** Gives the bin key. */
export const removeGoal = (name: string) => invoke<string>("goals_remove", { name });
const same = (g: Goal, name: string) => g.name.toLowerCase() === name.toLowerCase();
/** Changes one goal in the file of a day: null takes it out. Gives what stood there. */
export async function goalOf(date: string, name: string, to: (was?: Goal) => Goal | null | undefined): Promise<Goal | undefined> {
  const day = await readDay(date), was = day.goals.find((g) => same(g, name)), now = to(was);
  if (now === was) return was;
  await saverOf(date, day).save({ ...day, goals: [...day.goals.flatMap((g) => (g === was ? (now ? [now] : []) : [g])), ...(!was && now ? [now] : [])] });
  return was;
}

/** Targets come from goals.md; the day file only keeps progress. A goal only in the day file stays. */
export function mergeGoals(list: Goal[], day: Goal[]): Goal[] {
  const key = (g: Goal) => g.name.toLowerCase();
  const out = list.map((g) => ({ ...g, done: day.find((d) => key(d) === key(g))?.done ?? 0 }));
  // A name twice keeps the first: the goal lists are keyed by name.
  return [...out, ...day.filter((d) => !list.some((g) => key(g) === key(d)))]
    .filter((g, i, all) => all.findIndex((x) => key(x) === key(g)) === i);
}

/** YYYY-MM-DD in local time. */
export const iso = (d: Date) =>
  `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
