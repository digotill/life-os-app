// What the Plan page shows and does: the main list, the projects and the goals. How a change reaches its file: lists.svelte.ts.
import { offerBack } from "$lib/undo.svelte";
import { addItem, archiveGoal, createGoal, goals, setGoal, todos, type BigGoal, type Item } from "$lib/plan";
import { focus } from "$lib/focus.svelte";
import { Draft, fresh, Lines } from "$lib/lists.svelte";
import { Opened } from "$lib/opened.svelte";
import { lastUsed, Order } from "$lib/used.svelte";
import { renamed } from "$lib/steady";
import { saveAll } from "$lib/mind/autosave";
import { loose } from "$lib/shell/loose";
import { tick } from "svelte";
import { SvelteMap, SvelteSet } from "svelte/reactivity";
import type { From } from "./motion";
import { archiveEntry, createEntry, entries, moveStep, restoreEntry, setField, type Entry, type Step } from "./index";
import { above, areaOf, byTime, groupsOf, keyed, listsOf, MAIN, stem, withKind, type Group } from "./logic";

type Files = { main: Item[]; goals: BigGoal[]; projects: Entry[]; work: Entry[]; away: Entry[] };
/** A task in the air: over which group, and where between its rows. */
export type Spot = { id: string; at: number; y: number };

const FOLDED = "projects.folded";
const folds = (): string[] => { try { const v = JSON.parse(localStorage.getItem(FOLDED) ?? "[]"); return Array.isArray(v) ? v.map(String) : []; } catch { return []; } };
const AIMS = "goals.by";
const MANY = 8; // more projects than this start folded, until one is pressed

export class Desk extends Lines<Files> {
  order = new Order(); // the projects and goals by when they were used last, until the page opens again
  by = $state(localStorage.getItem(AIMS) === "date" ? "date" : "used"); // the goals can go by their date too
  groups = $derived(this.#groups(this.shown));

  folded = new SvelteSet<string>(folds());
  all = new SvelteSet<string>(); // groups that show their done tasks
  most = new SvelteMap<string, number>(); // how many rows of a list are built: as far as it is scrolled
  ticked = new SvelteSet<string>(); // ticked on this visit: they stay where they are, struck out, so nothing jumps under the mouse
  editing = $state(""); // the task or the group that is open for a change
  goals = new Opened("goals.open"); // the goals that show their steps
  reached = $state(""); // the goal whose last step was ticked just now
  asked = $state.raw<{ id: string; key: string; el: HTMLElement } | null>(null); // the task whose pop-up is open
  from: From | null = null; // where the next new row comes from (motion.ts)
  held = $state(""); // the task in the air
  spot = $state<Spot | null>(null);
  landing = $state(""); // where it lands, not drawn until it is there

  forms = $state<Record<"project" | "goal", Record<string, string> | null>>({ project: null, goal: null }); // the new one that is being typed
  draft = new Draft(); // the task that is being typed, and its list
  to = $state(MAIN);

  constructor() {
    super({ main: [], goals: [], projects: [], work: [], away: [] });
    loose.add(() => Object.values(this.forms).map((f) => (f ? f.title + f.area + f.due : "")).join("")); // a new one that was typed and folded away
  }
  protected read = async () => {
    const [main, aims, projects, work, a, b] = await Promise.all([todos(), goals(), entries("projects"), entries("work"), entries("projects", true), entries("work", true)]);
    if (localStorage.getItem(FOLDED) === null) {
      if (projects.length + work.length > MANY) for (const g of groupsOf(projects, work)) this.folded.add(g.id);
      this.#keepFolds();
    }
    const v = { main, goals: aims, projects, work, away: [...a, ...b] };
    this.order.take(this.#times(v));
    return v;
  };
  #groups(v: Files) { return listsOf(v.main, v.goals, v.projects, v.work, this.reached, this.order.at, this.by === "date" ? undefined : this.order.at); }
  #times = (v: Files) => lastUsed(this.#groups(v).slice(1).map(({ id, file, e }) => ({ id, file, mtime: e.mtime })), (x) => x.id, (x) => x.file);
  /** The page opens: what was used last stands first. */
  arrive() { this.ticked.clear(); this.order.open(this.loaded ? this.#times(this.shown) : []); }
  sortBy(by: string) { this.by = by === "date" ? "date" : "used"; try { localStorage.setItem(AIMS, this.by); } catch {} }
  protected flat = (v: Files) => this.#groups(v).flatMap((g) => keyed(g.id, g.items).map((x) => ({ ...x, file: g.file })));
  protected map = (v: Files, f: (key: string, it: Item) => Item | null) => this.#edit(v, (g) => keyed(g.id, g.items).flatMap(({ key, it }) => f(key, it) ?? []));
  protected rename = (v: Files, key: string, it: Item) => {
    const g = this.#groups(v).find((g) => g.items.includes(it));
    if (g) renamed(() => g.id, g.items, it, key);
  };
  /** The files with other tasks in their groups. */
  #edit(v: Files, edit: (g: Group) => Step[]): Files {
    const next = new Map(this.#groups(v).map((g) => [g.file, edit(g)]));
    const put = (l: Entry[]) => l.map((e) => ({ ...e, items: next.get(e.file) ?? e.items }));
    return { ...v, main: next.get(MAIN)!, goals: v.goals.map((g) => ({ ...g, steps: next.get(g.file) ?? g.steps })), projects: put(v.projects), work: put(v.work) };
  }

  /** The page is left: what was folded or opened stays so, a form does not. */
  leave() {
    this.editing = this.reached = "";
    this.asked = null;
    this.ticked.clear();
    this.all.clear();
    this.most.clear();
    if (!this.draft.text) this.to = MAIN;
  }

  group = (id: string) => this.groups.find((g) => g.id === id);
  /** The tasks of a group that stand in its list, and the done ones under it. The main list goes by date, the others as their files do. */
  rows(g: Group) {
    const list = keyed(g.id, g.items), here = (r: (typeof list)[number]) => !r.it.done || this.ticked.has(r.key);
    if (g.is === "main") list.sort((a, b) => byTime(a.it.date, a.it.text, b.it.date, b.it.text));
    return { open: list.filter(here), done: list.filter((r) => !here(r)) };
  }

  /** Opens a task or a head for a change, "" for none. What is open now is saved first; when that fails it stays, with its words. */
  async turn(key: string) { if (await saveAll()) this.editing = key; }

  // ---- Tasks ----

  /** A group as its file holds it right now. */
  #find(id: string) {
    const g = this.#groups(this.now).find((x) => x.id === id);
    if (!g) throw "That list is gone.";
    return g;
  }

  tick(key: string, done: boolean) {
    if (done) this.ticked.add(key); // unticked it is open, and stays in the list anyway
    const was = this.groups.filter((g) => g.is === "goal" && g.closed).map((g) => g.id);
    const p = super.tick(key, done);
    if (done) this.reached = this.groups.find((g) => g.is === "goal" && g.closed && !was.includes(g.id))?.id ?? this.reached;
    else if (this.group(this.reached)?.closed === false) this.reached = "";
    return p;
  }

  /** Adds a task to a list, and gives its key. The words of a list that was put away meanwhile go to the main list. */
  add = (list: string, text: string, date: string): string => {
    const g = this.group(list) ?? this.group(MAIN)!, words = withKind("", text), it = fresh(words, date);
    if (!it.text) return "";
    this.show((v) => this.#edit(v, (x) => (x.id === g.id ? [...x.items, it] : x.items)));
    this.put(it.text, () => addItem(g.file, words, date), () => this.add(list, text, date));
    return keyed(g.id, this.group(g.id)!.items).at(-1)!.key;
  };

  /** A new text, kind, date or list. The task keeps its line when only the words change. `box` is where its row stands now. */
  async change(id: string, key: string, it: Step, text: string, date: string, to: string, box: DOMRect) {
    if ((text !== it.text || date !== (it.date ?? "")) && !(await this.edit(key, text, date))) return false;
    if (to !== id) { this.from = { box, as: "row" }; this.move(id, key, to, Infinity); }
    return true;
  }

  /** Opens what can be done with a task, at `el`. */
  ask = (id: string, key: string, el: HTMLElement) => { this.asked = this.asked?.key === key ? null : { id, key, el }; };
  /** The focus clock, for one task. */
  start(name: string) {
    const { end, what } = focus; // the clock that ran before
    focus.go(name);
    offerBack(`${focus.minutes} minutes for:`, name, async () => { if (end > Date.now()) focus.go(what, end); else focus.stop(); });
  }

  /** Moves a task to place `at` of the rows a group shows. Returns its new key, "" when it stays where it is. */
  move(id: string, key: string, to: string, at: number): string {
    const from = this.group(id), there = this.group(to), it = from && keyed(id, from.items).find((x) => x.key === key)?.it;
    if (!from || !there || !it) return "";
    const rows = this.rows(there).open, i = to === id ? rows.findIndex((x) => x.key === key) : -1;
    if (i >= 0 && (there.is === "main" || at === i || at === i + 1)) return ""; // the main list goes by date
    const next = rows[at]; // the one it lands above
    this.show((v) => this.#edit(v, (g) => {
      const left = g.id === id ? g.items.filter((x) => x !== it) : [...g.items];
      if (g.id === to) left.splice(next ? left.indexOf(next.it) : left.length, 0, it);
      return left;
    }));
    tick().then(() => (this.from = null)); // its new list can be shut, then no row took it
    const mine = keyed(to, this.group(to)!.items).find((x) => x.it === it)?.key ?? "";
    if (this.ticked.has(key)) this.ticked.add(mine);
    this.run(() => this.at(key, (file, it) => {
      const b = next && this.flat(this.now).find((x) => x.key === next.key);
      return moveStep(file, it, this.#find(to).file, b ? above([b], 0) : null);
    }));
    return mine;
  }

  // ---- Groups ----

  fold(id: string, shut = !this.folded.has(id)) {
    if (shut) this.folded.add(id); else this.folded.delete(id);
    this.#keepFolds();
  }
  #keepFolds() { try { localStorage.setItem(FOLDED, JSON.stringify([...this.folded])); } catch {} }

  /** Makes a project or a goal and returns its id, "" when it did not work. */
  async make(is: "project" | "goal", v: Record<string, string>) {
    let file = "";
    await this.run(async () => (file = is === "goal" ? await createGoal(v.title, v.area, v.due) : await createEntry(v.title, [["Area", v.area], ["Colour", v.colour], ["Due", v.due]])));
    return this.groups.find((g) => g.file === file)?.id ?? "";
  }

  /** Writes what changed in the head of a group, and offers it back. */
  async set(id: string, next: Record<string, string>) {
    const g = this.group(id);
    if (!g) return false;
    const { title } = g;
    const was: Record<string, string> = {};
    for (const [k, v] of Object.entries(next)) {
      const old = k === "title" ? title : k === "area" ? areaOf(g.e) : k === "due" ? g.due : (g.e.fields[k] ?? "");
      if (v.trim() !== old) was[k] = old;
    }
    const keys = Object.keys(was);
    if (!keys.length) return true;
    const write = (v: Record<string, string>) => this.run(async () => {
      let { file } = this.#find(id);
      if (g.is === "goal") await setGoal(file, Object.fromEntries(keys.map((k) => [k === "due" ? "by" : k, v[k]])));
      else for (const k of keys) {
        const now = await setField(file, k, v[k]);
        this.order.rename(stem(file), stem(now)); // a new name gives the file a new name
        file = now;
      }
    });
    const ok = await write(next);
    if (ok) offerBack("Changed", title, async () => { if (!(await write(was))) throw this.problem; });
    return ok;
  }

  async putAway(id: string) {
    const g = this.group(id), title = g?.title ?? "";
    let file = "";
    const ok = await this.run(async () => (file = await (g?.is === "goal" ? archiveGoal : archiveEntry)(this.#find(id).file)));
    if (ok) offerBack("Put away", title, () => restoreEntry(file));
    return ok;
  }
  restore = (file: string) => this.run(() => restoreEntry(file));
}

export const desk = new Desk();
