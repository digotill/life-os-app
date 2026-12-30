// Pure helpers for the history lists (watched, read, played). No Tauri imports, so `npm test` runs it.

// @ts-ignore node strips types, so the test needs the .ts extension
import { slug } from "./cover-logic.ts";

export type Item = { line: number; raw: string; title: string; tag: string; rating: number; date: string | null; note: string };
export type Sort = "new" | "top" | "title";
/** "any", "none" (unrated) or "1" to "5". */
export type Stars = "any" | "none" | "1" | "2" | "3" | "4" | "5";

/** Without capitals and accents, so "amelie" finds "Amélie". */
const plain = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

/** Search, star filter and sort. Newest first puts undated items last; ties fall back to the file order, newest line first. */
export function shown(all: Item[], q: string, stars: Stars, sort: Sort): Item[] {
  const t = plain(q.trim());
  const keep = all.filter((e) =>
    (stars === "any" || (stars === "none" ? e.rating === 0 : e.rating === Number(stars))) &&
    (!t || plain(`${e.title} ${e.tag} ${e.note}`).includes(t)));
  const by = {
    new: (a: Item, b: Item) => (b.date ?? "").localeCompare(a.date ?? "") || b.line - a.line,
    top: (a: Item, b: Item) => b.rating - a.rating || (b.date ?? "").localeCompare(a.date ?? "") || b.line - a.line,
    title: (a: Item, b: Item) => a.title.localeCompare(b.title, undefined, { sensitivity: "base" }) || a.line - b.line,
  }[sort];
  return keep.sort(by);
}

/** The row he edits, in a list that was read again: the line can have moved, or got new stars. The old one when it is gone. */
export const again = (e: Item, all: Item[]) => all.find((x) => x.line === e.line && x.title === e.title) ?? all.find((x) => x.raw === e.raw) ?? e;

const NEAR: Record<string, string> = { show: "series", anime: "series", comic: "manga" }; // what one says "series" to, another calls "anime"
/** The line of a title in the list of finished ones. A film and a series can have one name, so its kind counts too: first the same one, then one
    near it. Of two lines the last, as history.rs has it. */
export function rowOf(all: Item[], title: string, tag = ""): Item | undefined {
  const want = tag === "show" ? "series" : tag, near = (t: string) => NEAR[t] ?? t, mine = all.filter((e) => slug(e.title) === slug(title));
  return mine.findLast((e) => e.tag === want) ?? mine.findLast((e) => !e.tag || !want || near(e.tag) === near(want));
}

/** Item count, rated count and the average of the rated ones, rounded to one decimal (0 when none are rated). */
export function summary(all: Item[]) {
  const rated = all.filter((e) => e.rating > 0);
  const avg = rated.length ? Math.round((rated.reduce((a, e) => a + e.rating, 0) / rated.length) * 10) / 10 : 0;
  return { count: all.length, rated: rated.length, avg };
}

/** How many items have each rating, index 0 for unrated and 1 to 5 for stars. */
export const tally = (all: Item[]) => [0, 1, 2, 3, 4, 5].map((r) => all.filter((e) => e.rating === r).length);

/** The rating a key sets: 1 to 5 sets it, 0 clears it, anything else is null. */
export const keyRating = (key: string) => (/^[0-5]$/.test(key) ? Number(key) : null);

/** The rating after an arrow key: right and up add one, left and down take one, kept within 1 to 5 (an unrated one starts at 1 or 5). */
export function arrow(current: number, key: string) {
  const up = key === "ArrowRight" || key === "ArrowUp", down = key === "ArrowLeft" || key === "ArrowDown";
  if (!up && !down) return null;
  if (!current) return up ? 1 : 5;
  return Math.min(5, Math.max(1, current + (up ? 1 : -1)));
}
