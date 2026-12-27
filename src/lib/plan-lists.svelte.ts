// The to-dos of a day, the habits and the vision board as their pages show and change them (lists.svelte.ts).
import { addHabit, addItem, allTasks, habits, habitTicks, removeHabit, setHabit, type Item, type Task } from "$lib/plan";
import type { Ticks } from "$lib/plan-logic";
import { addWords, board, removeTile, savePlaces, type Board, type Tile } from "$lib/projects";
import type { Place } from "$lib/projects/pinboard";
import { Draft, fresh, Lines, Lists } from "$lib/lists.svelte";
import { keyed, renamed } from "$lib/steady";

/** todo.md, and every dated step and task. */
class Todos extends Lines<Task[]> {
  draft = new Draft();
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
  draft = new Draft();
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
  remove(name: string) {
    this.show((v) => ({ ...v, list: v.list.filter((x) => !same(x, name)) }));
    return this.run(() => removeHabit(name), false);
  }
}

/** The vision board. The word of the year comes from the year file. */
class Vision extends Lists<Board> {
  draft = new Draft();
  constructor() { super({ word: "", tiles: [], places: [] }); }
  protected read = board;
  rows = (tiles: Tile[]) => keyed((t) => t.photo ?? "", tiles);

  add = (text: string): unknown => {
    const words = text.trim().split(/\s+/).join(" ");
    if (!words) return;
    this.show((v) => ({ ...v, tiles: [...v.tiles, { line: -1, raw: "", text: words, photo: null }] }));
    return this.put(words, () => addWords(text), () => this.add(text));
  };
  photo = (write: () => Promise<unknown>) => this.run(write, false);
  /** Where the pieces hang now, from the back to the front. */
  hang(places: Place[]) {
    this.show((v) => ({ ...v, places }));
    return this.run(() => savePlaces(places), false);
  }
  remove(key: string) {
    this.show((v) => ({ ...v, tiles: this.rows(v.tiles).filter((x) => x.key !== key).map((x) => x.it) }));
    return this.run(() => {
      const x = this.rows(this.now.tiles).find((x) => x.key === key);
      if (!x) throw "This tile is not on the board any more.";
      return removeTile(x.it);
    });
  }
}

export const todoList = new Todos();
export const habitList = new Habits();
export const vision = new Vision();
