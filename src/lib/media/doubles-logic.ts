// Double photos: what the page says and counts. src-tauri/src/doubles finds them. No Svelte or Tauri imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { bytes } from "./lib-logic.ts";

/** One photo of a group. `w` and `h` are 0 when the file is only in the cloud. `film` is the moving part of a live photo. `stays`: Clean all leaves it. */
export type Item = { game: string; name: string; path: string; size: number; mtime: number; key: string; thumb: string; cloud: boolean; w: number; h: number; film: string; stays: boolean };
/** The best one comes first. `sure`: nothing is lost when the others go, else `loses` says what only another one has. */
export type Same = { items: Item[]; sure: boolean; loses: "" | "film" | "part" | "edit" | "day" | "place" | "size" | "first" | "more" };
/** `colour`: one shot with other colours or a filter. `near`: shots of one moment. In both nothing is chosen. */
export type List = { same: Same[]; near: Item[][]; colour: Item[][] };
export type Pick = { keep: string; go: string[] };

const num = (n: number) => n.toLocaleString("en-GB");
export const copiesSay = (n: number) => `${num(n)} cop${n === 1 ? "y" : "ies"}`;
export const photosSay = (n: number) => `${num(n)} photo${n === 1 ? "" : "s"}`;

/** How many can go with one press, and their bytes. */
export function spare(same: Same[]) {
  const l = same.filter((s) => s.sure).flatMap((s) => s.items.slice(1));
  return { n: l.length, bytes: l.reduce((a, i) => a + i.size, 0) };
}
/** "HEIC", from the name of the file. */
export const typeOf = (i: Item) => { const e = /\.([a-z0-9]{1,5})$/i.exec(i.path)?.[1].toUpperCase() ?? ""; return e === "JPEG" ? "JPG" : e === "HEIF" ? "HEIC" : e; };
/** "4000 × 3000, HEIC, 3.2 MB". */
export const factsSay = (i: Item) => [i.w ? `${i.w} × ${i.h}` : "", typeOf(i), bytes(i.size)].filter(Boolean).join(", ");
const LOSES = { "": "", film: "A copy has its own live film", part: "A small part is different", edit: "One is an edited copy", day: "Only a copy knows the day", place: "Only a copy knows the place", size: "One is only in the cloud", first: "A copy may be the original", more: "A copy is the larger file" };
/** The type of the copies, when all have the same one. */
const goType = (s: Same) => { const t = new Set(s.items.slice(1).map(typeOf)); return t.size === 1 && [...t][0] ? `${[...t][0]}, ` : ""; };
/** What goes, or what would be lost with it. */
export const goesSay = (s: Same) => LOSES[s.loses] || `${copiesSay(s.items.length - 1)}, ${goType(s)}${bytes(s.items.slice(1).reduce((a, i) => a + i.size, 0))}`;

/** One stays, the others go. */
export const pickOf = (items: Item[], keep = 0): Pick => ({ keep: items[keep].key, go: items.filter((_, i) => i !== keep).map((i) => i.key) });
/** The list that a press is about. */
export type Part = "same" | "colour" | "near";
/** Every group where something goes, with what goes. In a row of shots more than one can stay, and all of an album do. */
export const picksOf = (groups: Item[][]): Pick[] => groups.map((l) => ({ keep: l.find((i) => i.stays)?.key ?? "", go: l.filter((i) => !i.stays).map((i) => i.key) })).filter((p) => p.keep && p.go.length);

/** One press for many groups: its words, what goes, and what it asks first when more than a copy is lost. */
export type Press = { key: string; part: Part; title: string; text: string; picks: Pick[]; n: number; ask: "" | string };
const press = (key: string, part: Part, groups: Item[][], title: (n: number) => string, text: string, ask = ""): Press => {
  const picks = picksOf(groups), size = groups.flat().reduce((a, i) => a + (i.stays ? 0 : i.size), 0), n = picks.reduce((a, p) => a + p.go.length, 0);
  return { key, part, picks, n, title: `${title(n)}, ${bytes(size)}`, text, ask };
};
/** The presses of one list, those with nothing to do left out. An edited copy looks the same, so nothing but the edit goes with it. */
export function presses(list: List, part: Part): Press[] {
  const of = (f: (s: Same) => boolean) => list.same.filter(f).map((s) => s.items);
  const l = part === "same" ? [
    press("sure", part, of((s) => s.sure), copiesSay, "The best one of each stays. The copies go to the bin."),
    press("edit", part, of((s) => s.loses === "edit"), (n) => `${num(n)} edited cop${n === 1 ? "y" : "ies"}`, "The one that says Stays is kept."),
    press("own", part, of((s) => !s.sure && s.loses !== "edit"), (n) => `${num(n)} to look at yourself`, "A copy has something that the best one lacks.", "Each has something the best one lacks: a day, a place, a film or a small part. That goes with it."),
  ] : part === "colour" ? [press("colour", part, list.colour, (n) => `${photosSay(n)} can go`, "The sharpest one of each says Stays and is kept.", "They are the same photos in other colours. One of each stays.")]
    : [press("near", part, list.near, (n) => `${photosSay(n)} can go`, "The sharpest ones say Stays and are kept.", "They are other shots of the same moment. The best of each stays, and all that are in an album.")];
  return l.filter((p) => p.n);
}
/** Pieces of a long list: each is one step of the work, and he can stop between two. */
export const pieces = <T>(l: T[], n: number): T[][] => Array.from({ length: Math.ceil(l.length / n) }, (_, i) => l.slice(i * n, i * n + n));

/** The list without photos that went. A group whose best one went, or with one photo left, is none any more. */
export function without(list: List, gone: Set<string>): List {
  const stay = (l: Item[]) => l.filter((i) => !gone.has(i.key));
  const some = (g: Item[][]) => g.map((l) => (l.some((i) => gone.has(i.key)) ? stay(l) : l)).filter((l) => l.length > 1);
  return {
    same: list.same.filter((s) => !gone.has(s.items[0].key)).map((s) => (s.items.some((i) => gone.has(i.key)) ? { ...s, items: stay(s.items) } : s)).filter((s) => s.items.length > 1),
    near: some(list.near), colour: some(list.colour),
  };
}
/** The list without one group, as he wants all of it. */
export function kept(list: List, items: Item[]): List {
  const other = (l: Item[]) => l.length !== items.length || l.some((i, n) => i.key !== items[n].key); // one photo can stand first in two groups
  return { same: list.same.filter((s) => other(s.items)), near: list.near.filter(other), colour: list.colour.filter(other) };
}

