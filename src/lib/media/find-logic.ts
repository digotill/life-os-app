// The search of Photos: what is typed is a month, a year, a person, an album, the name of a photo, or a thing that is in the picture.
// And the photos of this week in other years. No Tauri or $lib imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { wordsOf } from "./clips-logic.ts";
// @ts-ignore the same
import { stampOf } from "./names.ts";

/** `known`: the words that name a month, a year, a person or an album. `rest`: the others as they were typed, for the finder that looks at the pictures. */
export function sift(q: string, names: Iterable<string>, months: string[]) {
  const all = new Set([...names].flatMap((n) => wordsOf(n).split(" "))), known: string[] = [], rest: string[] = [];
  for (const typed of q.split(/\s+/)) {
    const w = wordsOf(typed);
    if (!w) continue;
    if (all.has(w) || /^(19|20)\d\d$/.test(w) || (w.length > 2 && months.some((m) => wordsOf(m).startsWith(w)))) known.push(w);
    else rest.push(typed);
  }
  return { known, rest: rest.join(" ") };
}

/** The files whose words have all that was typed, and the ones the finder saw the rest in. `says` holds the words of each file, in the same order. */
export function findsAll<T extends { key: string }>(list: T[], says: string[], q: string, known: string[], seen: ReadonlySet<string>): T[] {
  const typed = wordsOf(q).split(" ").filter(Boolean);
  return list.filter((c, i) => typed.every((w) => says[i].includes(w)) || (seen.has(c.key) && known.every((w) => says[i].includes(w))));
}

type Shot = { game: string; name: string; mtime: number };
const DAY = 86_400_000, NEAR = 3, MOST = 6;
/** One photo of each other year from the days around today, the newest year first. A photo counts only when its day is sure: the one in its
    name, or of its file, in the month it stands in. `best` goes first; the others take turns, a new one each day. */
export function memories<T extends Shot>(list: T[], today: Date, best: (c: T) => boolean): { year: number; c: T }[] {
  const by = new Map<number, T[]>(), now = Date.UTC(today.getFullYear(), today.getMonth(), today.getDate());
  for (const c of list) {
    const year = +c.game.slice(0, 4), m = +c.game.slice(5, 7) - 1;
    if (!year || year >= today.getFullYear() + 1 || Math.min(Math.abs(m - today.getMonth()), 12 - Math.abs(m - today.getMonth())) > 1) continue; // 24,000 photos: most go here
    const d = new Date(stampOf(c.name) ?? c.mtime);
    if (d.getFullYear() !== year || d.getMonth() !== m) continue;
    // The week may lie over New Year: 30 December 2024 belongs to 2 January 2025.
    for (const y of [year, year + 1, year - 1]) {
      if (y >= today.getFullYear() || Math.abs(Date.UTC(year, m, d.getDate()) - Date.UTC(y, today.getMonth(), today.getDate())) > NEAR * DAY) continue;
      by.set(y, [...(by.get(y) ?? []), c]);
      break;
    }
  }
  return [...by].sort((a, b) => b[0] - a[0]).slice(0, MOST).map(([year, l]) => {
    const liked = l.filter(best), from = liked.length ? liked : l;
    return { year, c: from[Math.floor(now / DAY) % from.length] };
  });
}

/** What the panel under the field offers for "when": the last three months there are, then the years before this one. */
export function whens(months: string[], name: (m: string) => string, year: number): string[] {
  const l = [...new Set(months)].filter((m) => /^\d{4}-\d\d$/.test(m)).sort().reverse();
  return [...new Set(l.slice(0, 3).map(name)), ...[...new Set(l.map((m) => m.slice(0, 4)))].filter((y) => +y < year).slice(0, 12)];
}
