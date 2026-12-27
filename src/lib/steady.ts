// Changes to the lists of the user's files, one after another, over all pages. Each finds its line again in what the file said last, so a
// quick second press never meets an old line. No Svelte or Tauri here: tests import it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { attempt, saving } from "./run.ts";

let line: Promise<unknown> = Promise.resolve(); // the changes of every list wait here for the one before them
let writes = 0; // a list that has not read since the last one reads before its next change

type News<T> = { shown?: T; problem?: string };

export class Steady<T> {
  /** What the file said last. */
  now: T;
  #read: () => Promise<T>;
  #tell: (x: News<T>) => void;
  #turn = 0; // a read that began before a change is old news and never draws over it
  #seen = -1;
  #ahead = 0; // changes on the page that are not in the file yet
  #why = ""; // what went wrong in changes that ran together: a later good one does not hide it

  /** `tell` gets what the page shows: the file, unless a change is still on its way there. */
  constructor(now: T, read: () => Promise<T>, tell: (x: News<T>) => void) {
    this.now = now;
    this.#read = read;
    this.#tell = tell;
  }

  load = async () => {
    const me = ++this.#turn, at = writes;
    try {
      const next = await this.#read();
      if (me !== this.#turn) return;
      this.now = next;
      this.#seen = at;
      this.#tell({ problem: this.#why, ...(this.#ahead ? {} : { shown: next }) });
    } catch (e) { if (me === this.#turn) this.#tell({ problem: String(e) }); }
  };
  /** The window came to the front. A change on its way reads the file itself. */
  refresh = async () => {
    this.#seen = -1;
    if (this.#ahead) return;
    this.#why = "";
    await this.load();
  };

  /** Writes a change after those before it. False when the file did not take it: then the page shows the file again.
      `needs`: the change looks a line up in `now`, so that has to be what the file says. */
  run(write: () => unknown, needs = true): Promise<boolean> {
    if (!this.#ahead++) this.#why = "";
    const p = line.then(async () => {
      if (needs && this.#seen !== writes) await this.load();
      this.#turn++;
      const save = async () => { try { await write(); } finally { writes++; this.#ahead--; } };
      const ok = await attempt(save, () => (this.#ahead ? undefined : this.load()), (problem) => { this.#why = problem; this.#tell({ problem }); });
      if (!ok && !this.#ahead) this.#tell({ shown: this.now });
      return ok;
    });
    line = p;
    return saving(p);
  }
}

// ---- The names of lines ----

const was = new Map<string, string>();
/** Every line of a list with a name that stays the same when lines above it come and go, when it is ticked, and after `renamed`. */
export function keyed<T extends { text: string }>(home: (it: T) => string, items: T[]): { key: string; it: T }[] {
  const seen = new Map<string, number>(), used = new Set<string>();
  return items.map((it) => {
    const own = `${home(it)}|${it.text}`, n = (seen.get(own) ?? 0) + 1;
    seen.set(own, n);
    let key = was.get(`${own}|${n}`) ?? `${own}|${n}`;
    while (used.has(key)) key += "'";
    used.add(key);
    return { key, it };
  });
}
/** The words of a line changed. It keeps its old name, so its row on the page stays the same one. */
export function renamed<T extends { text: string }>(home: (it: T) => string, items: T[], it: T, key: string) {
  const same = items.filter((x) => home(x) === home(it) && x.text === it.text);
  was.set(`${home(it)}|${it.text}|${same.indexOf(it) + 1}`, key);
}

/** A typed line as the file gives it back: one space between two words, and a date in brackets at the end is its date. */
export function typed(text: string, date: string): { text: string; date: string | null } {
  const words = text.trim().split(/\s+/).join(" ");
  const m = date ? null : /^(.*?)\s*\((\d{4}-\d{2}-\d{2})\)$/.exec(words);
  return m ? { text: m[1], date: m[2] } : { text: words, date: date || null };
}
