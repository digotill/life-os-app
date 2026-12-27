// The Top 3 and the goals of one day, saved change by change. A page never puts its own lists over the file: what it changed goes into
// the day as the file holds it now, so a line from the phone, the other computer or another page stays, and the tick stays too.
// No Svelte or Tauri here: tests/day-save.test.mjs runs it with a made-up disk.
type Line = { text: string; done: boolean };
type Goal = { name: string; done: number; target: number };
export type Day = { top: Line[]; goals: Goal[] };
/** `write` is refused when the file no longer holds `was`. It gives the day as the file holds it then, null when it waits for the laptop. */
export type Disk = { read: (date: string) => Promise<Day>; write: (date: string, day: Day, was: Day) => Promise<Day | null> };

/** Each line under its words. The second line with the same words has a name of its own. */
function named(lines: Line[]): Map<string, Line> {
  const m = new Map<string, Line>();
  for (const l of lines) { let k = l.text; while (m.has(k)) k += "\n"; m.set(k, l); }
  return m;
}
const order = (of: Map<string, unknown>, also: Map<string, unknown>) => [...of.keys()].filter((k) => also.has(k)).join("\0");

/** What `mine` changed since `base`, done to `theirs`. New words of a line count as a new line: when both gave it new words, both stay. */
export function joinTop(base: Line[], mine: Line[], theirs: Line[]): Line[] {
  const [B, M, T] = [named(base), named(mine), named(theirs)];
  // The order is that of the file, unless he moved lines here.
  const [first, second] = order(M, B) === order(B, M) ? [T, M] : [M, T];
  const out = [...first.keys()].filter((k) => !B.has(k) || second.has(k));
  let before: string | undefined;
  for (const k of second.keys()) {
    if (!out.includes(k)) { if (B.has(k)) continue; out.splice(before === undefined ? 0 : out.indexOf(before) + 1, 0, k); }
    before = k;
  }
  return out.map((k) => {
    const b = B.get(k), m = M.get(k), t = T.get(k);
    return { text: (m ?? t)!.text, done: !m ? t!.done : !t || (b && m.done !== b.done) ? m.done : b ? t.done : m.done || t.done };
  });
}

/** The same for the goals: a glass of water here and one there are two. */
export function joinGoals(base: Goal[], mine: Goal[], theirs: Goal[]): Goal[] {
  const key = (g: Goal) => g.name.toLowerCase(), find = (l: Goal[], g: Goal) => l.find((x) => key(x) === key(g));
  const own = mine.filter((g) => !find(base, g) || find(theirs, g)).map((g) => {
    const b = find(base, g), t = find(theirs, g);
    if (!t) return { ...g };
    const target = b && g.target === b.target ? t.target : g.target;
    return { ...g, target, done: Math.max(0, Math.min(Math.max(target, g.done, t.done), t.done + g.done - (b?.done ?? 0))) };
  });
  return [...own, ...theirs.filter((g) => !find(base, g) && !find(mine, g)).map((g) => ({ ...g }))];
}
const join = (base: Day, mine: Day, theirs: Day): Day => ({ top: joinTop(base.top, mine.top, theirs.top), goals: joinGoals(base.goals, mine.goals, theirs.goals) });

/** One day on a page, from the moment it was read. */
export class Saver {
  readonly date: string;
  #disk: Disk;
  #from: Day; // the page as it was when all its changes were in the file
  #file: Day; // the file as it was read or written last
  constructor(date: string, now: Day, disk: Disk) { this.date = date; this.#from = this.#file = now; this.#disk = disk; }

  /** Brings all that changed on the page into the file, and gives the day as the file holds it. A failed one is made up for by the next. */
  async save(page: Day): Promise<Day> {
    for (let tries = 0; ; tries++) {
      const day = join(this.#from, page, this.#file);
      try {
        this.#file = (await this.#disk.write(this.date, day, this.#file)) ?? day;
        this.#from = page;
        return this.#file;
      } catch (e) {
        if (tries > 4 || !String(e).startsWith("Changed on disk")) throw e;
        this.#file = await this.#disk.read(this.date);
      }
    }
  }
  /** The page shows what the last save gave. */
  shows() { this.#from = this.#file; }
}
