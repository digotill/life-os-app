// The to-dos of a day and the habits as their pages show and change them (lists.svelte.ts).
import { addHabit, addItem, allTasks, habits, habitTicks, moveHabit, removeHabit, renameHabit, setHabit, type Item, type Task } from "$lib/plan";
import type { Ticks } from "$lib/plan-logic";
import { Draft, fresh, Lines, Lists } from "$lib/lists.svelte";
import { keyed, renamed } from "$lib/steady";

/** todo.md, and every dated task. */
class Todos extends Lines<Task[]> {
  draft = new Draft("todo");
  constructor() { super([]); }
  protected read = allTasks;
  /** A file of the old Work page moves to projects\ when it changes: its lines keep their names. */
  #home = (t: { file: string }) => t.file.replace(/^work\//, "projects/");
  rows = (v: Task[]) => keyed(this.#home, v);
  protected flat = (v: Task[]) => this.rows(v).map(({ key, it }) => ({ key, it, file: it.file }));
  protected map = (v: Task[], f: (key: string, it: Item) => Item | null) => this.rows(v).flatMap(({ key, it }) => (f(key, it) as Task | null) ?? []);
  protected rename = (v: Task[], key: string, it: Item) => renamed(this.#home, v, it as Task, key);

  add = (text: string, date: string): unknown => {
    const it = { ...fresh(text, date), file: "todo.md", goal: "" };
    if (!it.text) return;
    this.show((v) => { const at = v.findLastIndex((t) => t.file === "todo.md") + 1; return [...v.slice(0, at), it, ...v.slice(at)]; });
    return this.put(it.text, () => addItem("todo.md", text, date), () => this.add(text, date));
  };
}

const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();
/** The habits, and every day's ticks: streaks and totals need the whole history, and the folder is small. */
class Habits extends Lists<{ list: string[]; ticks: Ticks }> {
  draft = new Draft("habit");
  constructor() { super({ list: [], ticks: {} }); }
  protected read = async () => {
    const [list, ticks] = await Promise.all([habits(), habitTicks("1970-01-01", "2999-12-31")]);
    return { list, ticks };
  };
  tick(name: string, day: string, done: boolean) {
    this.show(({ list, ticks }) => {
      const other = (ticks[day] ?? []).filter((x) => !same(x, name));
      return { list, ticks: { ...ticks, [day]: done ? [...other, name] : other } };
    });
    return this.run(() => setHabit(day, name, done), false);
  }
  add = (text: string): unknown => {
    const name = text.trim().split(/\s+/).join(" ");
    if (!name) return;
    this.show((v) => (v.list.some((x) => same(x, name)) ? v : { ...v, list: [...v.list, name] }));
    return this.put(name, () => addHabit(name), () => this.add(name));
  };
  /** Throws when another habit has that name, or when the file did not take it: the typed name stays in its field. Every tick of it goes with it. */
  async rename(old: string, to: string) {
    const name = to.trim().split(/\s+/).join(" ");
    if (!same(old, name) && this.shown.list.some((x) => same(x, name))) throw `${name} is already a habit`;
    if (await this.run(() => renameHabit(old, name), false)) return; // the field shows the new name until the list is read again
    const why = this.problem || "Not saved";
    this.problem = ""; // it is said beside the field
    throw why;
  }
  /** One place up or down. */
  move(name: string, by: 1 | -1) {
    const rest = this.shown.list.filter((x) => !same(x, name)), to = this.shown.list.findIndex((x) => same(x, name)) + by;
    if (to < 0 || to > rest.length) return;
    this.show((v) => ({ ...v, list: [...rest.slice(0, to), name, ...rest.slice(to)] }));
    return this.run(() => moveHabit(name, rest[to] ?? ""), false);
  }
  remove(name: string) {
    this.show((v) => ({ ...v, list: v.list.filter((x) => !same(x, name)) }));
    return this.run(() => removeHabit(name), false);
  }
}

export const todoList = new Todos();
export const habitList = new Habits();
