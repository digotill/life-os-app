// Goals, habits, to-dos, focus and year notes: Markdown files read and written by plan.rs.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { binned } from "$lib/undo.svelte";
import type { Session, Ticks } from "$lib/plan-logic";
import { entries } from "$lib/projects";

/** A checklist line. `file`, `line` and `raw` let a write find it again; plan.rs refuses if the file changed. */
export type Item = { line: number; raw: string; text: string; done: boolean; date: string | null };
export type BigGoal = { file: string; title: string; area: string; by: string | null; steps: Item[]; /** when its file changed last, in ms since 1970 */ mtime?: number };
export type Year = { word: string; note: string };

export const goals = () => ask<BigGoal[]>("plan_goals");
export const createGoal = (title: string, area: string, by: string) => invoke<string>("plan_goal_create", { title, area, by });
/** A new name, area and date; the file keeps its own name. */
/** Only what changed: the file may have a newer one of the rest. */
export const setGoal = (file: string, { title, area, by }: { title?: string; area?: string; by?: string }) => invoke<void>("plan_goal_set", { file, title, area, by });
/** Puts a goal away; returns where its file went, for `restoreEntry`. */
export const archiveGoal = (file: string) => invoke<string>("plan_goal_archive", { file });

export const todos = () => ask<Item[]>("plan_todos");
export const addItem = (file: string, text: string, date: string) => invoke<void>("plan_item_add", { file, text, date });
export const editItem = (file: string, it: Item, text: string, date: string) => invoke<void>("plan_item_set", { file, line: it.line, raw: it.raw, text, date });
export const setDone = (file: string, it: Item, done: boolean) => invoke<void>("plan_item_done", { file, line: it.line, raw: it.raw, done });
export const removeItem = (file: string, it: Item) => invoke<string>("plan_item_remove", { file, line: it.line, raw: it.raw }).then(binned(it.text));

export const habits = () => invoke<string[]>("plan_habits");
export const addHabit = (name: string) => invoke<void>("plan_habit_add", { name });
export const removeHabit = (name: string) => invoke<string>("plan_habit_remove", { name }).then(binned(name));
export const habitTicks = (from: string, to: string) => invoke<Ticks>("plan_habit_ticks", { from, to });
export const setHabit = (date: string, name: string, done: boolean) => invoke<void>("plan_habit_set", { date, name, done });

/** What the file of a day says of it: its Top 3 with a tick, the to-dos ticked (null: nothing was written down), and the meals cooked. */
export const dayLook = (date: string) => invoke<{ top: string[]; done: string[] | null; cooked: string[] }>("day_look", { date });

export const focusLog = () => ask<Session[]>("plan_focus");
export const logFocus = (s: Session) => invoke<void>("plan_focus_log", { ...s });

/** `mtime` is ms since 1970 (0 = no file); pass it back as `since` and a save fails if the file changed after it. */
export const year = (y: number) => invoke<Year & { mtime: number }>("plan_year", { year: y });
/** Returns the new mtime. */
export const saveYear = (y: number, v: Year, since: number) => invoke<number>("plan_year_save", { year: y, ...v, since });

/** Every to-do plus dated goal steps and project tasks, each with the file it lives in. `goal` is the "Goal · name" tag shown under the text. */
export type Task = Item & { file: string; goal: string };
export async function allTasks(): Promise<Task[]> {
  const [t, g, p, w] = await Promise.all([todos(), goals(), entries("projects"), entries("work")]);
  const dated = (list: typeof p, tag: string) => list.flatMap((x) => x.items.filter((s) => s.date).map((s) => ({ ...s, file: x.file, goal: `${tag} · ${x.title}` })));
  return [
    ...t.map((i) => ({ ...i, file: "todo.md", goal: "" })),
    ...g.flatMap((x) => x.steps.filter((s) => s.date).map((s) => ({ ...s, file: x.file, goal: `Goal · ${x.title}` }))),
    ...dated(p, "Project"),
    ...dated(w, "Project"),
  ];
}
