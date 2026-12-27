// The review of new photos (routes/photos/review): what stands on the wall, in which piles, and what the lines say.
// The files are the work of src-tauri/src/review. No Svelte or Tauri imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { bytes } from "./lib-logic.ts";
// @ts-ignore the same
import { fmtDate, fmtNum, fmtTime } from "../fmt.ts";

/** One in the library that looks the same. Not `sure`: only the picture says so. `larger`: the new one is clearly larger. */
export type Twin = { rel: string; sure: boolean; larger: boolean };
/** One that waits. `film` is the film of a live photo, `at` its moment in seconds, `pile` the number it shares with shots of the same moment, 0 for none. */
export type Item = { rel: string; film: string; at: number; size: number; mtime: number; key: string; thumb: boolean; w: number; h: number; dated: boolean; shot: boolean; pile: number; twin: Twin | null };
/** What the zips and the waiting folder hold (review_state in Rust). */
export type State = {
  /** the old Camera Roll: not looked at yet, and those only in the cloud */ roll: number; cloud: number; /** nothing of it was looked at yet */ roll_new: boolean;
  zips: number; bytes: number; spent: number; freed: number; waiting: number; larger: number; marks: number; have: number; twice: number; bad: number;
  broken: string[]; others: number; kinds: string[]; going: boolean; zip: number; of: number; done: number; all: number; why: string;
};
export type Filter = "all" | "photos" | "films" | "shots" | "alike";
export const FILTERS: [Filter, string][] = [["all", "All"], ["photos", "Photos"], ["films", "Films"], ["shots", "Screenshots"], ["alike", "Nearly the same"]];

/** One tile: a picture, a film, or the shots of one moment with the sharpest one first. */
export type Tile = { id: string; items: Item[] };
export type Group = { key: string; items: Tile[]; head: number };

export const isFilm = (rel: string) => /\.(mp4|m4v|mov|webm|mkv|avi|ogv|3gp)$/i.test(rel);
/** `2019-07` from its folder, "" for one without a day. */
export const monthOf = (i: Item) => (i.dated ? i.rel.split("/")[1] : "");
/** Surely there already, only smaller: it stands behind "you have already" and not on the wall. */
export const isLarger = (i: Item) => !!i.twin?.sure;
const fits = (i: Item, f: Filter) => f === "all" || (f === "films" ? isFilm(i.rel) : f === "shots" ? i.shot : f === "photos" ? !isFilm(i.rel) && !i.shot : i.pile > 0);

/** The things in their order as tiles. A pile is one tile; with `open` each of its shots is one. A pile of which one is left is no pile. */
function tiles(items: Item[], open: boolean): Tile[] {
  const piles = new Map<number, Tile>(), out: Tile[] = [];
  for (const i of items) {
    const was = !open && i.pile ? piles.get(i.pile) : undefined;
    if (was) { was.items.push(i); continue; }
    const t = { id: i.rel, items: [i] };
    if (i.pile) piles.set(i.pile, t);
    out.push(t);
  }
  return out;
}

/** The wall: by month, those without a day last. "Nearly the same" has one block for each pile, all its shots side by side. */
export function groupsOf(items: Item[], filter: Filter, head: number): Group[] {
  const list = items.filter((i) => !isLarger(i) && fits(i, filter));
  if (filter === "alike") {
    const by = new Map<number, Item[]>();
    for (const i of list) by.has(i.pile) ? by.get(i.pile)!.push(i) : by.set(i.pile, [i]);
    return [...by].filter(([, l]) => l.length > 1).map(([pile, l]) => ({ key: `pile ${pile}`, items: tiles(l, true), head }));
  }
  const by = new Map<string, Tile[]>();
  for (const t of tiles(list, false)) { const m = monthOf(t.items[0]); by.has(m) ? by.get(m)!.push(t) : by.set(m, [t]); }
  return [...by].map(([key, items]) => ({ key, items, head }));
}

/** How many a filter shows. */
export const countOf = (items: Item[], f: Filter) => {
  if (f !== "alike") return items.filter((i) => !isLarger(i) && fits(i, f)).length;
  return groupsOf(items, f, 0).reduce((n, g) => n + g.items.length, 0);
};

const day = (i: Item) => { const d = new Date(i.at * 1000); return `${d.getFullYear()} ${d.getMonth()} ${d.getDate()}`; };
/** All of the days that have a picked one. One without a day brings no other. */
export function wholeDays(all: Item[], picked: (rel: string) => boolean): string[] {
  const days = new Set(all.filter((i) => i.dated && picked(i.rel)).map(day));
  return all.filter((i) => picked(i.rel) || (i.dated && days.has(day(i)))).map((i) => i.rel);
}

/** Which place the large view goes to when these leave: the first one after it that stays, else the last one before it, -1 for none. As a path. */
export function nextAfter(shown: Item[], at: number, gone: Set<string>): string {
  const left = (i: Item) => !gone.has(i.rel);
  return (shown.slice(at + 1).find(left) ?? shown.slice(0, at).findLast(left))?.rel ?? "";
}

export const parts = <T>(l: T[], n: number): T[][] => Array.from({ length: Math.ceil(l.length / n) }, (_, i) => l.slice(i * n, (i + 1) * n));
/** It looks the same as one of his, is clearly better, and is of the same kind: it can take its place. A film never takes the place of a photo. */
export const canReplace = (i: Item) => !!i.twin?.larger && isFilm(i.rel) === isFilm(i.twin.rel);
/** How many better ones there are, with the bytes of his and of the new ones. */
export type Better = { n: number; before: number; after: number };

// ---- Words ----

const count = (n: number, one: string, many = `${one}s`) => `${fmtNum(n)} ${n === 1 ? one : many}`;
/** "3 photos, 1 film" */
export function whatSays(items: { rel: string }[]) {
  const films = items.filter((i) => isFilm(i.rel)).length, photos = items.length - films;
  return [photos || !films ? count(photos, "photo") : "", films ? count(films, "film") : ""].filter(Boolean).join(", ");
}
/** The old Camera Roll of OneDrive, which is read like a zip. */
export const rollSays = (s: State) => `${count(s.roll, "photo or film", "photos and films")} ${s.roll === 1 ? "lies" : "lie"} in the old Camera Roll.`;
export const cloudSays = (s: State) => (s.cloud ? `${fmtNum(s.cloud)} ${s.roll ? "more " : "of the old Camera Roll "}${s.cloud === 1 ? "is" : "are"} only in the cloud. To get ${s.cloud === 1 ? "it" : "them"} too, right click the folder Camera Roll and choose Always keep on this device.` : "");
export const zipsSays = (s: State) => `${count(s.zips, "file")} from Google ${s.zips === 1 ? "is" : "are"} here.`;
/** How far the reading is. Before the first photo it looks through the lists of all files. */
export const goingSays = (s: State) => (!s.of ? "Looking at the files" : !s.all ? `Looking through file ${fmtNum(s.zip)} of ${fmtNum(s.of)}` : `File ${fmtNum(s.zip)} of ${fmtNum(s.of)}. ${fmtNum(s.done)} of ${count(s.all, "photo and film", "photos and films")} looked at.`);
/** The title of the page: how many wait. The line beside it only says what the title does not. */
export const waitSays = (waiting: number) => (waiting ? `${fmtNum(waiting)} to look at` : "New photos");
export const mayHaveSays = (marks: number) => (marks ? `${fmtNum(marks)} you may have already` : "");
/** What replacing does to the disk. The old ones stay 7 days in the bin, so nothing gets free at once. */
export const betterSays = (b: Better) => `${b.n === 1 ? "Your old one" : "Your old ones"}, ${bytes(b.before)}, ${b.n === 1 ? "waits" : "wait"} 7 days in the bin. ${b.after > b.before ? `Photos then takes ${bytes(b.after - b.before)} more.` : "Photos then takes no more room."}`;
export const doubtSays = (n: number) => `${fmtNum(n)} ${n === 1 ? "is" : "are"} not surely the same. ${n === 1 ? "It waits" : "They wait"} in Review, marked "You may have this".`;
export const haveSays = (n: number) => `${fmtNum(n)} you have already`;
/** A button of a month: all `n` of it, or with some picked the `n` others. */
export const takesSays = (verb: string, n: number, others: boolean) => (others ? `${verb} the other ${n === 1 ? "one" : fmtNum(n)}` : n === 1 ? `${verb} it` : `${verb} all ${fmtNum(n)}`);
/** What did not come, and what can go now. One sentence each. */
export function restSays(s: State): string[] {
  const l: string[] = [];
  if (s.cloud && !s.roll && !s.going) l.push(cloudSays(s));
  if (s.bad) l.push(`${count(s.bad, "photo or film", "photos or films")} could not be read.`);
  if (s.others) l.push(`${count(s.others, "file")} of a kind that Photos cannot show stayed in the zips (${s.kinds.slice(0, 6).join(", ")}${s.kinds.length > 6 ? " and more" : ""}).`);
  if (s.spent && !s.zips && !s.going && !s.broken.length) {
    const zips = `${count(s.spent, "zip file")} in Downloads`;
    // Nothing here says that they can go while something is only in there.
    l.push(s.bad || s.others ? `All is read. What did not come is only in the ${zips}, ${bytes(s.freed)}.` : `All is read. The ${zips} can go now, ${bytes(s.freed)}.`);
  }
  return l;
}
export const brokenSays = (names: string[]) => (names.length ? `${names.length === 1 ? `${names[0]} is` : `${fmtNum(names.length)} files are`} broken. Download ${names.length === 1 ? "it" : "them"} from Google again${names.length === 1 ? "" : `: ${names.join(", ")}`}.` : "");
/** `4,000 x 3,000, 3.2 MB` */
export const sizeSays = (w: number, h: number, size: number) => [w && h ? `${fmtNum(w)} x ${fmtNum(h)}` : "", bytes(size)].filter(Boolean).join(", ");
/** The day and the time of one, or that nobody knows it. */
export const momentSays = (i: { at: number; dated: boolean }) => { const d = new Date(i.at * 1000); return i.dated ? `${fmtDate(d, { day: "numeric", month: "long", year: "numeric" })}, ${fmtTime(d, { hour: "2-digit", minute: "2-digit" })}` : "No date"; };
export const monthSays = (key: string) => (key ? [fmtDate(new Date(+key.slice(0, 4), +key.slice(5, 7) - 1), { month: "long" }), key.slice(0, 4)] : ["No date", ""]);
