// Habits, to-dos, focus and year notes: Markdown files read and written by plan.rs.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { binned } from "$lib/undo.svelte";
import type { Session, Ticks } from "$lib/plan-logic";
import { entries } from "$lib/projects";

/** A checklist line. `file`, `line` and `raw` let a write find it again; plan.rs refuses if the file changed. */
export type Item = { line: number; raw: string; text: string; done: boolean; date: string | null; /** what the user wants anyway, offered once it is ticked */ treat?: string | null };
export type Year = { word: string; note: string };

export const todos = () => ask<Item[]>("plan_todos");
export const addItem = (file: string, text: string, date: string) => invoke<void>("plan_item_add", { file, text, date });
export const editItem = (file: string, it: Item, text: string, date: string) => invoke<void>("plan_item_set", { file, line: it.line, raw: it.raw, text, date });
export const setTreat = (file: string, it: Item, treat: string) => invoke<void>("plan_item_treat", { file, line: it.line, raw: it.raw, treat });
export const setDone = (file: string, it: Item, done: boolean) => invoke<void>("plan_item_done", { file, line: it.line, raw: it.raw, done });
export const removeItem = (file: string, it: Item) => invoke<string>("plan_item_remove", { file, line: it.line, raw: it.raw }).then(binned(it.text));

export const habits = () => invoke<string[]>("plan_habits");
export const addHabit = (name: string) => invoke<void>("plan_habit_add", { name });
export const removeHabit = (name: string) => invoke<string>("plan_habit_remove", { name }).then(binned(name));
/** Another name for it: its ticks of every day go with it. */
export const renameHabit = (old: string, name: string) => invoke<void>("plan_habit_rename", { old, new: name });
export const habitTicks = (from: string, to: string) => invoke<Ticks>("plan_habit_ticks", { from, to });
export const setHabit = (date: string, name: string, done: boolean) => invoke<void>("plan_habit_set", { date, name, done });

/** What the file of a day says of it: its Top 3 with a tick, the to-dos ticked (null: nothing was written down), and the meals cooked. */
export const dayLook = (date: string) => invoke<{ top: string[]; done: string[] | null; cooked: string[] }>("day_look", { date });

export const focusLog = () => ask<Session[]>("plan_focus");
/** In front of `before`, or behind the last one when it is "". */
export const moveHabit = (name: string, before: string) => invoke<void>("plan_habit_move", { name, before });
/** Its day and its start stay. */
export const editFocus = (s: Session) => invoke<void>("plan_focus_edit", { ...s });
export const removeFocus = (s: Session) => invoke<string>("plan_focus_remove", { date: s.date, time: s.time });
export const logFocus = (s: Session) => invoke<void>("plan_focus_log", { ...s });

/** `mtime` is ms since 1970 (0 = no file); pass it back as `since` and a save fails if the file changed after it. */
export const year = (y: number) => invoke<Year & { mtime: number }>("plan_year", { year: y });
/** Returns the new mtime. */
export const saveYear = (y: number, v: Year, since: number) => invoke<number>("plan_year_save", { year: y, ...v, since });

/** Every to-do plus dated project tasks, each with the file it lives in. `goal` is the "Project · name" tag shown under the text. */
export type Task = Item & { file: string; goal: string };
export async function allTasks(): Promise<Task[]> {
  const [t, p, w] = await Promise.all([todos(), entries("projects"), entries("work")]);
  const dated = (list: typeof p) => list.flatMap((x) => x.items.filter((s) => s.date).map((s) => ({ ...s, file: x.file, goal: `Project · ${x.title}` })));
  return [
    ...t.map((i) => ({ ...i, file: "todo.md", goal: "" })),
    ...dated(p),
    ...dated(w),
  ];
}
