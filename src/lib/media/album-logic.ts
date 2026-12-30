// What an album shows: photos, screenshots and clips together. No Svelte or Tauri imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { clipDate } from "./lib-logic.ts";

export type Kind = "photos" | "clips" | "shots";
const GAMING = /\/(?:03_Gaming\/(Clips|Screenshots)|_private\/(clips|shots))\/(.+)$/i;
const kindIn = (g: RegExpExecArray): Kind => (/^c/i.test(g[1] ?? g[2]) ? "clips" : "shots");

/** The other folders of clips and screenshots, such as the one of Windows: their path, and what their files begin with in an album
    (`shots/~Windows/`, see captures.rs). Each scan tells them, and no file of them is on a page before that. */
const others = new Map<string, string>();
export function learnFolders(list: { path: string; named?: string }[]) {
  for (const { path, named } of list) {
    if (!named) continue;
    const head = named.split("/", 2).join("/") + "/";
    others.set(path.slice(0, path.length - named.length + head.length), head);
  }
}
const other = (path: string) => { for (const [dir, head] of others) if (path.startsWith(dir)) return head + path.slice(dir.length); };

/** What a file is, by the folder it stands in, on the walls or hidden. */
export const kindOfFile = (path: string): Kind => { const o = other(path); if (o) return o.startsWith("c") ? "clips" : "shots"; const g = GAMING.exec(path); return g ? kindIn(g) : "photos"; };

/** The path an album line holds. A photo's is relative to the Photos folder, `2024/2024-03/a.jpg`; a clip is `clips/<Game>/a.mp4`, a
    screenshot `shots/<Game>/a.png`. A hidden file has the same one. */
export function relOf(path: string, root: string) {
  const g = GAMING.exec(path);
  return other(path) ?? (g ? `${kindIn(g)}/${g[3]}` : path.slice(root.length + 1).replace(/^_private\//i, ""));
}

/** The album's photos in the library's order (by date). A photo that is gone, or private, is not in the library, so it is skipped. */
export function albumPhotos<T extends { path: string; live?: { path: string } }>(library: T[], root: string, items: string[]) {
  const set = new Set(items);
  return set.size ? library.filter((c) => relsOf(c, root).some((r) => set.has(r))) : [];
}

// ---- Live photos: a phone saves one as a picture and a short film with the same name ----
const FILM = /\.(mp4|m4v|mov|webm|mkv|avi|ogv)$/i, HEIC = /\.hei[cf]$/i;
const MOST = 40 * 2 ** 20; // bytes: three seconds are never more, so a larger film with that name is its own
/** Most files end in .jpg or .heic. Their last letter says it, and the test for films is only asked for the few others. */
const picture = (path: string) => { const l = path.charCodeAt(path.length - 1) | 32; return l === 103 || l === 99; }; // g, c: jpg, jpeg, png, heic
/** One thing for the two files: the film goes out of the list and stands as `live` on its picture. The same list when it has none. */
type Live<T> = { path: string; size: number; live?: T };
const joined = new WeakMap<object, unknown>(); // a list is never changed, only replaced: the page can have it joined ahead
export function joinLive<T extends Live<T>>(list: T[]): T[] {
  let all = joined.get(list) as T[] | undefined;
  if (!all) joined.set(list, (all = join(list)));
  return all;
}
function join<T extends Live<T>>(list: T[]): T[] {
  const films = new Map<string, T>();
  for (const c of list) if (c.size <= MOST && !picture(c.path) && FILM.test(c.path)) films.set(c.path.replace(FILM, "").toLowerCase(), c); // IMG_1.MOV, or IMG_1.HEIC.MOV
  if (!films.size) return list;
  const by = new Map<T, T>(); // film -> its picture
  for (const c of list) {
    if (!picture(c.path) && FILM.test(c.path)) continue;
    const low = c.path.toLowerCase(), f = films.get(low) ?? films.get(low.replace(/\.[^./\\]+$/, ""));
    if (f && (!by.has(f) || (HEIC.test(c.path) && !HEIC.test(by.get(f)!.path)))) by.set(f, c);
  }
  if (!by.size) return list;
  const film = new Map([...by].map(([f, c]) => [c, f]));
  return list.flatMap((c) => (by.has(c) ? [] : film.has(c) ? [{ ...c, live: film.get(c) }] : [c]));
}
/** The files of these things: of a live photo both. */
export const filesOf = <T extends { live?: T }>(items: T[]): T[] => items.flatMap((c) => (c.live ? [c, c.live] : [c]));
/** What the lines of an album call it. */
export const relsOf = (c: { path: string; live?: { path: string } }, root: string) => (c.live ? [relOf(c.path, root), relOf(c.live.path, root)] : [relOf(c.path, root)]);

export const SHOWS = ["photo", "video", "live"] as const;
export type Shows = (typeof SHOWS)[number];
export const showOf = (c: { path: string; live?: unknown }): Shows => (c.live ? "live" : FILM.test(c.path) ? "video" : "photo");
/** What shows after a press on one of the three. With the last one off all of them show: an empty wall helps nobody. */
export const pressed = (on: Shows[], one: Shows): Shows[] => { const next = SHOWS.filter((s) => on.includes(s) !== (s === one)); return next.length ? next : [...SHOWS]; };

type Thing = { path: string; game: string; name: string; mtime: number };
const pad = (n: number) => String(n).padStart(2, "0");
/** The month a file stands under, such as 2026-07: a photo has it from its folder, all else from its date: a name that is no month left the page empty. */
export const monthOf = (c: Thing) => { if (/^\d{4}-\d\d$/.test(c.game) && kindOfFile(c.path) === "photos") return c.game; const d = new Date(clipDate(c)); return `${d.getFullYear()}-${pad(d.getMonth() + 1)}`; };

/** Photos, then clips and screenshots by their date, all by month with the newest first. Photos alone keep the order they came in. */
export function together<T extends Thing>(photos: T[], captured: T[]) {
  if (!captured.length) return photos;
  const month = new Map([...photos, ...captured].map((c) => [c, monthOf(c)]));
  return [...photos, ...captured.toSorted((a, b) => clipDate(b) - clipDate(a))].sort((a, b) => month.get(b)!.localeCompare(month.get(a)!)); // it keeps the order in a month
}

const ONE: [Kind, string][] = [["photos", "photo"], ["shots", "screenshot"], ["clips", "clip"]];
/** "3 photos, 1 clip": what a list holds, by kind. */
export function countSays(list: { path: string }[]) {
  const n: Record<Kind, number> = { photos: 0, shots: 0, clips: 0 };
  for (const c of list) n[kindOfFile(c.path)]++;
  return ONE.filter(([k]) => n[k] || (k === "photos" && !list.length)).map(([k, one]) => `${n[k].toLocaleString("en-GB")} ${one}${n[k] === 1 ? "" : "s"}`).join(", ");
}

/** What the photo frame can show: still pictures that are on this PC, so it never starts a download. */
export const stills = <T extends { path: string; cloud: boolean }>(list: T[]) =>
  list.filter((c) => !c.cloud && /\.(jpe?g|png|webp|gif|bmp|hei[cf])$/i.test(c.path));
