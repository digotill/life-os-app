// The search of Photos: what is typed is a month, a year, a person, an album, the name of a photo, or a thing that is in the picture.
// No Tauri or $lib imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { wordsOf } from "./clips-logic.ts";

/** Small words that say nothing about a picture, and what a picture is called. "photos of snow in January" looks for snow. */
const SMALL = new Set("a an and at by for from in my of on our some the to with all any show me find photo photos picture pictures pic pics image images".split(" "));

/** `known`: the words that name a month, a year or a person. `rest`: the others as they were typed, for the finder that looks at the pictures. */
export function sift(q: string, people: Iterable<string>, months: string[]) {
  const all = new Set([...people].flatMap((n) => wordsOf(n).split(" "))), known: string[] = [], rest: string[] = [];
  for (const typed of q.split(/\s+/)) {
    const w = wordsOf(typed);
    if (!w) continue;
    if (all.has(w) || /^(19|20)\d\d$/.test(w) || (w.length > 2 && months.some((m) => wordsOf(m).startsWith(w)))) known.push(w);
    else rest.push(typed);
  }
  const small = (w: string | undefined) => w !== undefined && SMALL.has(wordsOf(w));
  while (small(rest[0])) rest.shift();
  while (small(rest.at(-1))) rest.pop();
  return { known, rest: rest.join(" ") };
}

/** What the finder saw: the keys, the best first, and how many of them surely show it. The others come close. */
export type Seen = { keys: string[]; sure: number };

/**
 * What the search finds. `hits` surely fit: their own words have all that was typed, or the finder is sure. `near` comes close: skiing for "snowy mountain".
 * Both stand best first, and a photo whose own words have a part of what was typed goes ahead of the others: "Norway snow" begins with the snow in the album Norway.
 * `says` holds the words of each file, in the same order as `list`. Where the finder saw nothing, `hits` keeps the order of the list.
 */
export function findsAll<T extends { key: string }>(list: T[], says: string[], known: string[], rest: string, seen: Seen): { hits: T[]; near: T[] } {
  const typed = wordsOf(rest).split(" ").filter((w) => w && !SMALL.has(w)), at = new Map(seen.keys.map((k, i) => [k, i]));
  const hits: [number, T][] = [], near: [number, T][] = [];
  list.forEach((c, i) => {
    if (!known.every((w) => says[i].includes(w))) return;
    const own = ` ${says[i]} `, whole = typed.filter((w) => own.includes(` ${w} `)).length, place = at.get(c.key);
    if (whole === typed.length) hits.push([-2 * at.size, c]);
    else if (place !== undefined) (place < seen.sure ? hits : near).push([place - (whole ? at.size : 0), c]);
    // "car" is a part of Carla: that comes after the cars.
    else if (typed.every((w) => own.includes(w))) (seen.sure ? near : hits).push([at.size, c]);
  });
  const best = (l: [number, T][]) => l.sort((a, b) => a[0] - b[0]).map((x) => x[1]);
  return { hits: best(hits), near: best(near) };
}

/** What the panel under the field offers for "when": the last three months there are, then the years before this one. */
export function whens(months: string[], name: (m: string) => string, year: number): string[] {
  const l = [...new Set(months)].filter((m) => /^\d{4}-\d\d$/.test(m)).sort().reverse();
  return [...new Set(l.slice(0, 3).map(name)), ...[...new Set(l.map((m) => m.slice(0, 4)))].filter((y) => +y < year).slice(0, 12)];
}
