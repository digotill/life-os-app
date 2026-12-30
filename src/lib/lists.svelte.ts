// The lists of a page and their files (steady.ts). A change shows at once, then goes to its file. One copy lives as long as the
// app, so a second visit shows full at once and a change goes on when its page is left.
import { editItem, removeItem, setDone, setTreat, type Item } from "$lib/plan";
import { ready } from "$lib/treat.svelte";
import { ymd } from "$lib/plan-logic";
import { noteDone, noteMove } from "$lib/overview/kept.svelte";
import { sameOr } from "$lib/remember";
import { loose } from "$lib/shell/loose";
import { Steady, typed } from "$lib/steady";
import { typedDay } from "$lib/typed-day";

export const GONE = "This line changed elsewhere while you typed. Try again adds your words as a new line.";
/** Typed words that no file took yet, with the way to send them once more. */
export type Lost = { what: string; again: () => unknown };

export abstract class Lists<T> {
  shown = $state.raw() as T;
  loaded = $state(false);
  problem = $state("");
  lost = $state.raw<Lost[]>([]);
  today = $state(ymd(new Date()));
  #files: Steady<T>;

  constructor(empty: T) {
    loose.add(() => this.lost.map((x) => x.what).join(" "));
    this.shown = empty;
    this.#files = new Steady(empty, () => this.read(), (x) => {
      if (x.shown !== undefined) this.shown = sameOr(this.shown, x.shown);
      if (x.problem !== undefined) this.problem = x.problem;
      this.loaded = true;
    });
  }
  protected abstract read: () => Promise<T>;

  /** What the files said last. */
  protected get now() { return this.#files.now; }
  load = () => { this.today = ymd(new Date()); return this.#files.load(); }; // the window can stay open past midnight
  refresh = () => { this.today = ymd(new Date()); return this.#files.refresh(); };

  /** Shows a change before the files have it. */
  protected show(edit: (shown: T) => T) { this.shown = edit(this.shown); }
  protected run(write: () => unknown, needs = true) { return this.#files.run(write, needs); }
  /** The same for a typed line: when no file takes it its words wait in `lost`, and the field is free for the next one. */
  protected async put(what: string, write: () => unknown, again: () => unknown) {
    const ok = await this.run(write, false);
    if (!ok) this.lost = [...this.lost, { what, again }];
    return ok;
  }
  /** Words typed over a line that is gone meanwhile: the other computer renamed it or took it out. They wait like those no file took. */
  strand(what: string, again: () => unknown) {
    this.lost = [...this.lost, { what, again }];
    this.problem = GONE;
  }
  /** Sends the lost words once more. */
  again() {
    const list = this.lost;
    this.lost = [];
    this.problem = "";
    for (const x of list) x.again();
  }
}

/** A line of a list, with its file and the name that stays the same (`keyed`). */
export type Line = { key: string; file: string; it: Item };

/** A line that was just typed, until its file is read again. */
export const fresh = (text: string, date: string): Item => ({ line: -1, raw: "", done: false, ...typed(text, date) });
/** Words in a field that no key sent yet. The list keeps them while its page is away. Each lives as long as the app. */
export class Draft {
  /** `name`: its words come back after a crash. */
  constructor(name: string) { loose.add(() => this.text, name, () => ({ text: this.text, date: this.date }), (v) => { this.text = String(v.text); this.date = String(v.date); }); }
  text = $state("");
  date = $state("");
  off = $state.raw<string[]>([]); // words that were read as a day or a time, and taken back
  on = $state(""); // the day of its page, for a time without a day
  /** What the words say for a to-do (typed-day.ts). */
  read = $derived(typedDay(this.text, new Date(), this.off, this.date, this.on));
  /** Gives the words and empties the field at once, so a second Enter cannot add them twice. */
  take() {
    const { text, date } = this;
    this.text = this.date = "";
    this.off = [];
    return { text, date };
  }
  /** The same for a to-do: the day and the time in its words go to their places. */
  send() {
    const { text, date } = this.read;
    this.take();
    return { text, date };
  }
}

/** Lists of lines with a tick, over one file or many. */
export abstract class Lines<T> extends Lists<T> {
  protected abstract flat: (v: T) => Line[];
  /** The lists with each line as `f` gives it back; null takes it out. */
  protected abstract map: (v: T, f: (key: string, it: Item) => Item | null) => T;
  /** The line keeps its name when its words change. */
  protected abstract rename: (v: T, key: string, it: Item) => void;

  /** Writes to a line as its file holds it now. When something else changed the file, it reads once more and tries again. */
  protected async at<R>(key: string, write: (file: string, it: Item) => Promise<R>): Promise<R> {
    const find = () => {
      const x = this.flat(this.now).find((x) => x.key === key);
      if (!x) throw "This line is not in the file any more.";
      if (x.it.line < 0) throw "The laptop does not have this line yet. Try again when it is on.";
      return write(x.file, x.it);
    };
    try { return await find(); } catch (e) {
      if (!String(e).startsWith("The file changed")) throw e;
      await this.load();
      return find();
    }
  }

  tick(key: string, done: boolean) {
    ready(this.flat(this.shown).find((x) => x.key === key)?.it, done);
    this.show((v) => this.map(v, (k, it) => (k === key ? { ...it, done } : it)));
    return this.run(() => this.at(key, async (file, it) => { await setDone(file, it, done); noteDone(it.text, done); }));
  }
  remove(key: string) {
    this.show((v) => this.map(v, (k, it) => (k === key ? null : it)));
    return this.run(() => this.at(key, removeItem));
  }
  /** What waits behind it, "" for nothing. */
  treat(key: string, treat: string) {
    this.show((v) => this.map(v, (k, it) => (k === key ? { ...it, treat: treat.trim() || null } : it)));
    return this.run(() => this.at(key, (file, it) => setTreat(file, it, treat)));
  }
  /** New words and a new date. */
  edit(key: string, text: string, date: string) {
    let now: Item | undefined;
    this.show((v) => this.map(v, (k, it) => (k === key ? (now = { ...it, text, date: date || null }) : it)));
    if (now) this.rename(this.shown, key, now);
    return this.run(() => this.at(key, async (file, it) => { await editItem(file, it, text, date); noteMove(it, text, date); }));
  }
}

/** Reads the lists now and each time the window comes to the front. Call it while the page is made. */
export function keepFresh<T>(list: Lists<T>) {
  $effect(() => {
    const again = () => list.refresh(); // its own: many pages listen for one list
    window.addEventListener("focus", again);
    return () => window.removeEventListener("focus", again);
  });
  return list.load();
}
