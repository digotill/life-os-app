// Finding and showing on the pages of Notes. Pure functions, so `npm test` runs them.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fold } from "../search-text.ts";

/** Lower case and no accents, with every letter still in its place, so what is found can be marked in the text itself. */
export const plain = fold;

export const wordsOf = (q: string) => plain(q).split(/\s+/).filter(Boolean);

/** Looks through one kind of thing. Each is read once and then remembered, so a letter in the field costs nothing with 2,000 notes. */
export function finder<T extends object>(textOf: (x: T) => [title: string, text: string]) {
  const read = new WeakMap<T, [string, string]>();
  const of = (x: T) => {
    let r = read.get(x);
    if (!r) read.set(x, (r = textOf(x).map(plain) as [string, string]));
    return r;
  };
  /** Those that hold every word, in any order. A title with all of them comes first. */
  return (all: T[], words: string[]): T[] => {
    if (!words.length) return all;
    const first: T[] = [], then: T[] = [];
    for (const x of all) {
      const [title, text] = of(x);
      if (words.every((w) => title.includes(w))) first.push(x);
      else if (words.every((w) => title.includes(w) || text.includes(w))) then.push(x);
    }
    return [...first, ...then];
  };
}

/** A text cut where one of the words stands in it, for the marks. */
export function marked(text: string, words: string[]): { t: string; hit: boolean }[] {
  if (!words.length || !text) return [{ t: text, hit: false }];
  const low = plain(text), out: { t: string; hit: boolean }[] = [];
  let from = 0;
  while (from < text.length) {
    let at = -1, size = 0;
    for (const w of words) {
      const i = low.indexOf(w, from);
      if (i >= 0 && (at < 0 || i < at || (i === at && w.length > size))) [at, size] = [i, w.length];
    }
    if (at < 0) break;
    if (at > from) out.push({ t: text.slice(from, at), hit: false });
    out.push({ t: text.slice(at, at + size), hit: true });
    from = at + size;
  }
  if (from < text.length) out.push({ t: text.slice(from), hit: false });
  return out;
}

const PEEK = 400;
/** What a tile shows of a note: its first lines, or those from the line that holds a word he looks for. */
export function peek(body: string, words: string[] = []): string {
  const top = body.slice(0, PEEK);
  if (!words.length) return top;
  const low = plain(body), hits = words.map((w) => low.indexOf(w)).filter((i) => i >= 0);
  const at = hits.length ? Math.min(...hits) : 0;
  if (at < 150 && top.slice(0, at).split("\n").length <= 4) return top; // in view already
  let start = body.lastIndexOf("\n", at) + 1;
  if (at - start > 90) start = body.indexOf(" ", at - 50) + 1 || at - 50; // one long line: from a little before the word
  if (start > at) start = at;
  return `\u2026${body.slice(start, start + PEEK)}`;
}

/** The lines of a list its tile shows, by their place: those he looks for first, then the open ones, then the ticked ones. */
export function linesFor(items: { text: string; done: boolean }[], words: string[] = [], n = 5): number[] {
  const rank = (x: { text: string; done: boolean }) => {
    const low = words.length ? plain(x.text) : "";
    return (words.some((w) => low.includes(w)) ? 0 : 2) + (x.done ? 1 : 0);
  };
  return items.map((x, i) => [rank(x), i]).sort((a, b) => a[0] - b[0] || a[1] - b[1]).slice(0, n).map(([, i]) => i);
}

/** The cards of a wall by column. `gone` is where one that left stood, so it comes back to that place. */
export type Seats = { cols: string[][]; gone: Record<string, [col: number, at: number]> };
/** Gives each card its column: the first time in their order, each in the column that is the shortest by then. After that a card stays in its
    column, and only what comes or goes changes one: something new stands on top (or at the end) of the shortest. `tall` is the height of a card. */
export function seats(was: Seats | null, files: string[], cols: number, top: boolean, tall: (file: string) => number = () => 1): Seats {
  const shortest = (all: number[]) => all.indexOf(Math.min(...all));
  if (!was?.cols.some((c) => c.length) || was.cols.length !== cols) {
    const out: string[][] = Array.from({ length: cols }, () => []), ends = out.map(() => 0);
    for (const f of files) { const c = shortest(ends); out[c].push(f); ends[c] += tall(f); }
    return { cols: out, gone: {} };
  }
  const here = new Set(files), gone = { ...was.gone };
  const out = was.cols.map((col, c) => col.filter((f, i) => { if (!here.has(f)) gone[f] = [c, i]; return here.has(f); }));
  const there = new Set(out.flat());
  // From the last one up, so that several new ones on top of one column stand in their order.
  for (const f of files.filter((f) => !there.has(f)).toReversed()) {
    const back = gone[f];
    delete gone[f];
    if (back) { out[back[0]].splice(back[1], 0, f); continue; }
    const col = out[shortest(out.map((c) => c.reduce((sum, x) => sum + tall(x), 0)))];
    if (top) col.unshift(f); else col.push(f);
  }
  return { cols: out, gone };
}

/** The list just read, with each thing that did not change kept as it was: only what changed is drawn and read again. */
export function keepSame<T extends object>(old: T[], now: T[], id: (x: T) => string, same: (a: T, b: T) => boolean): T[] {
  const was = new Map(old.map((x) => [id(x), x]));
  const next = now.map((x) => { const o = was.get(id(x)); return o && same(o, x) ? o : x; });
  return next.length === old.length && next.every((x, i) => x === old[i]) ? old : next;
}
