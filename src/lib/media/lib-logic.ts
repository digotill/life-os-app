// Pure helpers for the library pages. No Tauri or $lib imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { clipName, stampOf } from "./names.ts";

export type Prog = { rel: string; pos: number; done: boolean };

/** A video counts as watched from this share of its length: the end credits are left out. */
export const NEAR_END = 0.9;
export const nearEnd = (pos: number, duration: number) => duration > 0 && pos / duration >= NEAR_END;
/** Next pressed from this share on means he skipped the credits, so the episode counts as watched. */
export const skipEnd = (pos: number, duration: number) => duration > 0 && pos / duration >= 0.8;

/** The places with this one last, as in the file. Always a new object: in one that Svelte watches, a key that is taken out and put back
    keeps its old place, and Continue went on showing the title before. */
export function openedLast(map: Record<string, Prog>, p: Prog): Record<string, Prog> {
  const { [p.rel]: _, ...rest } = map;
  return { ...rest, [p.rel]: p };
}

/** Where playback starts: the saved second, unless that is in the first seconds. One he has seen goes on too when he stopped in the
    middle of it again; in its end credits it starts anew. */
export const resumeAt = (p: Prog | undefined, duration = 0) => (!p || p.pos < 5 || (p.done && nearEnd(p.pos, duration)) ? 0 : p.pos);

/** `1:05` or `1:02:03`. */
export function clock(sec: number) {
  const s = Math.max(0, Math.floor(sec));
  const [h, m, r] = [Math.floor(s / 3600), Math.floor((s % 3600) / 60), s % 60];
  const two = (n: number) => String(n).padStart(2, "0");
  return h ? `${h}:${two(m)}:${two(r)}` : `${m}:${two(r)}`;
}

/** `700 MB` or `1.4 GB`. */
export function bytes(n: number) {
  if (n >= 1e9) return `${(n / 1e9).toFixed(1)} GB`;
  if (n >= 1e6) return `${Math.round(n / 1e6)} MB`;
  return `${Math.max(1, Math.round(n / 1e3))} KB`;
}

type Item = { rel: string };
/** How late he opened a file, -1 for never: `prog` lists the files in the order he opened them.
    `began` is where a place counts: 5 seconds, or page 2. */
function opened(prog: Record<string, Prog>, began: number) {
  const order = new Map(Object.keys(prog).map((rel, i) => [rel, i]));
  return (e: Item) => (prog[e.rel]?.done || (prog[e.rel]?.pos ?? 0) >= began ? order.get(e.rel)! : -1);
}

/** The item a Continue button opens: the one he stopped in, or the next after the one he finished last; else the first not done, else the first. */
export function resumeIndex<T extends Item>(items: T[], prog: Record<string, Prog>, began = 5, can: (e: T) => boolean = () => true) {
  const when = opened(prog, began), open = (e: T) => !prog[e.rel]?.done && can(e);
  const last = items.reduce((m, e, i) => (when(e) >= 0 && (m < 0 || when(e) > when(items[m])) ? i : m), -1);
  const next = items.findIndex((e, i) => i >= last && open(e));
  return Math.max(0, next < 0 ? items.findIndex(open) : next);
}

/** The same for a channel, which lists the newest first: the video he stopped in last, else the newest he has not seen. */
export function newestIndex<T extends Item>(items: T[], prog: Record<string, Prog>, began = 5) {
  const when = opened(prog, began), half = (e: T) => !prog[e.rel]?.done && when(e) >= 0;
  const last = items.reduce((m, e, i) => (half(e) && (m < 0 || when(e) > when(items[m])) ? i : m), -1);
  return last >= 0 ? last : Math.max(0, items.findIndex((e) => !prog[e.rel]?.done));
}

/** What the top of Watch and Read shows, and which of its items to open: the title he opened last and has not finished, else the newest one never opened.
    `seen` titles are in the list of finished ones: a single file there is done, but a show can have new episodes. */
export function tonight<E extends Item & { mtime: number }, T extends { name: string; items: E[] }>(titles: (T & { items: E[] })[], prog: Record<string, Prog>, began: number, can: (e: E) => boolean = () => true, seen: (name: string) => boolean = () => false) {
  const when = opened(prog, began);
  let best: T | undefined, last = -1, born = -1;
  for (const t of titles) {
    if (!t.items.some((e) => !prog[e.rel]?.done && can(e))) continue;
    const mine = Math.max(...t.items.map(when)), age = Math.max(...t.items.map((e) => e.mtime));
    if (mine >= 0 ? mine > last && !(t.items.length === 1 && seen(t.name)) : last < 0 && age > born && !seen(t.name)) [best, last, born] = [t, mine, age];
  }
  return best && { title: best, at: resumeIndex(best.items, prog, began, can), going: last >= 0 };
}

/** `38 min` or `1 h 20 min`. */
export function span(sec: number) {
  const m = Math.max(1, Math.round(sec / 60)), h = Math.floor(m / 60);
  return [h && `${h} h`, (m % 60 || !h) && `${m % 60} min`].filter(Boolean).join(" ");
}

/** Time played, in words: `38 min`, `3 h 30 min`, and from 10 hours on only the hours, `10 hours`. Less than that is not rounded, as the
    games of a week must add up to its sum. */
export function hours(sec: number) {
  const h = Math.round(sec / 3600);
  return sec < 36000 - 30 && Math.round(sec / 60) % 60 ? span(sec) : h ? `${h} hour${h === 1 ? "" : "s"}` : span(sec);
}

/** The chapters that count: one that the app cannot open is never read, so with it no series would ever be finished. */
export const counted = <T extends { kind: string }>(items: T[]) => (items.some((e) => e.kind !== "cbr") ? items.filter((e) => e.kind !== "cbr") : items);

/** The titles he began and has not finished first, the last one opened on top. The rest keep their order. */
export function begunFirst<T extends { items: Item[] }>(titles: T[], prog: Record<string, Prog>, began: number): T[] {
  const when = opened(prog, began);
  const late = new Map(titles.map((t) => [t, t.items.every((e) => prog[e.rel]?.done) ? -1 : Math.max(-1, ...t.items.map(when))]));
  return [...titles].sort((a, b) => late.get(b)! - late.get(a)!);
}

/** The page to open (0-based) for a saved 1-based page; a chapter that was left on its last page starts again. */
export const startPage = (p: Prog | undefined, count: number) => (!p || (p.done && p.pos >= count) ? 0 : Math.min(Math.max(p.pos - 1, 0), count - 1));

/** Grid sizes: the target row height in px. */
/** Two lists of files that say the same: then the page draws nothing again. With 29,000 photos this is far quicker than to compare them as text. */
export const sameFiles = <T extends { path: string; key: string; thumb: string; cloud: boolean }>(a: T[], b: T[]) =>
  a.length === b.length && a.every((c, i) => c.path === b[i].path && c.key === b[i].key && c.thumb === b[i].thumb && c.cloud === b[i].cloud);
/** What another look at the photos found, against the list the page has: first `gone` leaves it, then each of `came` goes to its place. */
export type Few<C, F> = { mark: string; gone: string[]; came: [number, C][]; review: F[] };
export function patched<C extends { path: string }, F, P extends { library: C[]; review: F[]; mark?: string }>(had: P, few: Few<C, F>): P {
  const gone = new Set(few.gone), library = gone.size ? had.library.filter((c) => !gone.has(c.path)) : [...had.library];
  for (const [i, c] of few.came) library.splice(i, 0, c);
  return { ...had, library, review: few.review, mark: few.mark };
}
export const ROW_HEIGHTS = { s: 140, m: 200, l: 280 } as const;
export type TileSize = keyof typeof ROW_HEIGHTS;
export const tileSize = (v: unknown): TileSize => (v === "s" || v === "l" ? v : "m");

/** The photos that have no preview yet, in the order of the list. `failed` holds the keys that could not be read. */
export const toMake = <T extends { key: string; thumb: string; cloud: boolean }>(list: T[], failed: Set<string>) =>
  new Map(list.filter((c) => !c.thumb && !c.cloud && !failed.has(c.key)).map((c) => [c.key, c]));
/** The wishes that nobody sees any more: `asked` are on their way, true for the ones that the page asked for because they were in view. */
export const toDrop = (asked: Map<string, boolean>, visible: Pick<Set<string>, "has">) => [...asked].filter(([k, seen]) => seen && !visible.has(k)).map(([k]) => k);

/** The tiles on screen whose preview is an old small one. */
export const nextToSharpen = <T extends { key: string }>(small: Map<string, T>, visible: Iterable<string>) => {
  for (const k of visible) { const c = small.get(k); if (c) return c; }
};

export type Sort = "new" | "old" | "len" | "size" | "name";
export const SORTS: [Sort, string][] = [["new", "Newest"], ["old", "Oldest"], ["len", "Longest"], ["size", "Biggest"], ["name", "Name"]];
export const sortOf = (v: unknown, clips: boolean): Sort => (SORTS.some(([id]) => id === v) && (clips || v !== "len") ? (v as Sort) : "new");

/** When it was made: the date the recorder wrote in the name, else the file time. */
export const clipDate = (c: { name: string; mtime: number }) => stampOf(c.name) ?? c.mtime;

/** A sorted copy. `len` maps a clip key to seconds; a clip with no known length goes last. */
export function sortClips<T extends { key: string; game: string; name: string; size: number; mtime: number }>(list: T[], by: Sort, len: Record<string, number> = {}) {
  const says = new Map(list.map((c) => [c, { at: clipDate(c), name: clipName(c) }])); // read once each, not at every compare
  const nm = (a: T, b: T) => says.get(a)!.name.localeCompare(says.get(b)!.name, undefined, { numeric: true, sensitivity: "base" });
  const cmp: Record<Sort, (a: T, b: T) => number> = {
    new: (a, b) => says.get(b)!.at - says.get(a)!.at,
    old: (a, b) => says.get(a)!.at - says.get(b)!.at,
    len: (a, b) => (len[b.key] ?? -1) - (len[a.key] ?? -1),
    size: (a, b) => b.size - a.size,
    name: nm,
  };
  return [...list].sort((a, b) => cmp[by](a, b) || nm(a, b));
}

/** The message for a link that is not a YouTube video link, or "" when it is one. The app checks again. */
export function ytLink(link: string) {
  const l = link.trim();
  const m = /^https?:\/\/([^/?#\s]+)\/\S+/i.exec(l);
  const host = (m?.[1] ?? "").toLowerCase().replace(/^(www|m)\./, "");
  return ["youtube.com", "music.youtube.com", "youtu.be"].includes(host) ? "" : "That is not a YouTube link. Paste a link from youtube.com or youtu.be.";
}

/** The picked list after a drag from one tile to another: everything between is turned on or off, the rest stays as it was. */
export function stretch(base: string[], paths: string[], from: number, to: number, on: boolean): string[] {
  const range = new Set(paths.slice(Math.min(from, to), Math.max(from, to) + 1));
  if (!on) return base.filter((p) => !range.has(p));
  const had = new Set(base);
  return [...base, ...[...range].filter((p) => !had.has(p))];
}

/** A swipe counts when it went far enough, or was a flick in the same direction. */
export const swipeEnd = (distance: number, speed: number, need: number) => Math.abs(distance) > need || (Math.abs(distance) > 20 && speed * distance > 0 && Math.abs(speed) > 0.4);

/** Where the bar of a scroll bar stands, in pixels: undefined when the page is not longer than the screen. */
export function barAt(top: number, page: number, screen: number, long: number, least = 48) {
  const far = page - screen;
  if (far < 24 || long < least) return;
  const h = Math.max(least, Math.round((screen / page) * long)), part = Math.max(0, Math.min(1, top / far));
  return { h, y: Math.round(part * (long - h)), part };
}
/** How far the page is scrolled when the bar, `h` high, is pulled to `y`. */
export const scrollFor = (y: number, h: number, page: number, screen: number, long: number) => (long > h ? Math.max(0, Math.min(1, y / (long - h))) * (page - screen) : 0);
