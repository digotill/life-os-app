// The user's own files, listed read only by library.rs and served by Tauri's asset protocol.
import type { Sponsor } from "./lib-logic";
import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { patched, type Few, type Prog } from "./lib-logic";
import { binned } from "$lib/undo.svelte";
import { inDialog } from "$lib/idle/dialogs";
import type { Added, Dated, Later } from "./add-logic";
import { fileSays } from "./names";
import { onPhone } from "$lib/phone";
import { learnFolders } from "./album-logic";

/** After a move to the bin: offers Undo for what went, and says how many stayed. `says`: what it is called when all of it went. */
const went = (paths: string[], one: string, says?: string) => (keys: string[]) => {
  binned(says && keys.length === paths.length ? says : paths.length === 1 ? fileSays(paths[0]) : `${keys.length} ${one}${keys.length === 1 ? "" : "s"}`)(keys);
  const left = paths.length - keys.length;
  if (left > 0) throw `${left} of ${paths.length} ${one}s stayed. Another program has ${left > 1 ? "them" : "it"} open.`;
  return keys;
};

export type Entry = { name: string; sub: string; rel: string; path: string; size: number; mtime: number; kind: string; bad: string; art: string; /** the name of its small picture, and that picture when it is made; only a video has them */ key?: string; thumb?: string; /** online only: to read it would download it */ cloud?: boolean };
export type Group = { name: string; items: Entry[] };
export type Library = { root: string; movies: Entry[]; youtube: Entry[]; series: Group[]; anime: Group[]; manga: Group[]; comics: Group[] };
export type Clip = { game: string; name: string; path: string; size: number; mtime: number; key: string; thumb: string; cloud: boolean; /** its preview is an old one of 320 px, to be made again */ small?: boolean; /** the film of a live photo (joinLive) */ live?: Clip; /** its name in an album, for one of the folders beside 03_Gaming */ named?: string };

const KINDS = ["movies", "youtube", "series", "anime", "manga", "comics"] as const;
/** Each page asks for its own shelves: Read never waits for the films. Without `part` it is all of them. */
export const scan = async (part: "watch" | "read" | "" = "") => {
  const l = await invoke<Library>("library_scan", { part });
  const mine = KINDS.filter((k) => !part || (part === "read") === (k === "manga" || k === "comics"));
  localStorage.setItem("media.held", JSON.stringify({ ...held(), ...Object.fromEntries(mine.map((k) => [k, l[k].length])) }));
  return l;
};
/** The pages of a chapter that is a folder of images, read when it opens. */
export const chapterPages = (path: string) => invoke<string[]>("library_pages", { path });
/** How many titles each shelf had at the last scan, so a page can hold their places while it loads. */
export function held(): Record<(typeof KINDS)[number], number> {
  let n: Record<string, unknown> = {};
  try { n = JSON.parse(localStorage.getItem("media.held") ?? "{}") ?? {}; } catch { /* a broken value counts as none */ }
  return Object.fromEntries(KINDS.map((k) => [k, Number(n[k]) || 0])) as Record<(typeof KINDS)[number], number>;
}
/** Moves a show's folder between Series and Anime; where he stopped moves with it. */
export const showKind = (name: string, anime: boolean) => invoke<void>("show_kind", { name, anime });
export const clips = (kind: "clips" | "shots") => invoke<Clip[]>("clips_scan", { kind }).then((l) => { learnFolders(l); return l; });
/** Moves files of any kind to the bin, with one Undo for all. When one kind cannot go, the others still do. */
export async function recycle(by: { photos?: string[]; clips?: string[]; shots?: string[] }, says?: string) {
  const keys: string[] = [], kinds = (["photos", "clips", "shots"] as const).filter((k) => by[k]?.length), all = kinds.flatMap((k) => by[k]!);
  let err: unknown;
  for (const kind of kinds) await (kind === "photos" ? invoke<string[]>("photos_recycle", { paths: by[kind] }) : invoke<string[]>("clips_recycle", { kind, paths: by[kind] })).then((k) => keys.push(...k), (e) => (err ??= e));
  if (!keys.length && err) throw err;
  return went(all, kinds.length > 1 ? "file" : { photos: "photo", clips: "clip", shots: "screenshot" }[kinds[0] ?? "photos"], says)(keys);
}
/** Renames a picture or video where it is; the extension and a clip's date stay, and a taken name gets a number. */
export type Renamed = { path: string; name: string; key: string; thumb: string; rel: string; target: string };
/** Into the folder of another game, a new one too. */
export const mediaGame = (kind: "clips" | "shots", path: string, game: string) => invoke<Renamed>("media_game", { kind, path, game });
export const mediaRename = (kind: "photos" | "clips" | "shots", path: string, name: string) => invoke<Renamed>("media_rename", { kind, path, name });
/** Puts the file, and a picture's image, on the clipboard. Returns the line to show. */
export const mediaCopy = (kind: "photos" | "clips" | "shots", path: string) => invoke<string>("media_copy", { kind, path });
/** Many files at once, to paste together: the paths of each kind. */
export const mediaCopyMany = (by: Record<string, string[]>) => invoke<void>("media_copy_many", { by });
/** Saves an edited photo or screenshot, with the date and the place of the original: beside it, or `over` it. Then `kept` is the one before
 *  it in the bin, for `mediaUncut`. `same`: nothing was cut or turned, so the faces found in it stay where they are. */
export const mediaCut = async (kind: "photos" | "clips" | "shots", path: string, pic: Blob, over = false, same = false) => invoke<Clip & { kept: string }>("media_cut", new Uint8Array(await pic.arrayBuffer()), { headers: { kind, path: encodeURIComponent(path), over: over ? "1" : "", same: same ? "1" : "" } });
/** Undo of a save over a photo: the one before it comes back, the edited one goes to the bin. */
export const mediaUncut = (kind: "photos" | "clips" | "shots", path: string, kept: string, same: boolean) => invoke<Clip>("media_uncut", { kind, path, kept, same });
/** Moves a YouTube download and its subtitles to the trash folder. */
export const youtubeDelete = (path: string) => invoke<string[]>("youtube_delete", { path }).then(binned(fileSays(path)));
export const subs = (path: string) => invoke<string | null>("library_subs", { path });
/** Where the intro of an episode starts and ends, in seconds, found by the sound it shares with the episode beside it. */
/** Where a YouTube video has its sponsors, in seconds. `of`: how long it was when they were marked, 0 = not known. */
export const sponsors = (path: string) => invoke<Sponsor[]>("sponsor_find", { path });
export const intro = (path: string) => invoke<[number, number] | null>("intro_find", { path });
export const progress = () => invoke<Prog[]>("progress_list");
/** Notes files as seen, all at once. It gives what `unsee` needs to put their old places back. */
export const see = (rels: string[]) => invoke<unknown>("progress_seen", { rels });
export const unsee = (seen: unknown) => invoke<void>("progress_unseen", { seen });
export const setProgress = (rel: string, pos: number, done: boolean) => invoke<void>("progress_set", { rel, pos, done });

/** A path from the library as a URL the page may load. In the browser dev mock a path that starts with `/` is already one. */
// Video and audio go through stream://, which sends 16 MB per range reply; the asset protocol sends 1 MB and playback stalls.
// What is behind the PIN goes that way too, its pictures with it: there the lock is asked at each read (stream.rs).
const HIDDEN = /[\\/]_private[\\/]/i, PLAYS = /\.(mp4|m4v|mov|webm|mkv|m4a|mp3|flac|ogg|wav)$/i;
const anew = new Map<string, string>(); // files that were written again under the same name: their address needs another end
/** This file has another picture in it now. `key` is its new one. */
export const written = (c: Clip) => void anew.set(c.path, c.key);
export function url(path: string) {
  if (path.startsWith("data:") || path.startsWith("blob:")) return path;
  const [file, again = anew.get(path)] = path.split("?"); // no Windows file has a ? in its name: what follows asks for a picture that was made again
  return (path.startsWith("/") ? file : convertFileSrc(file, PLAYS.test(file) || HIDDEN.test(file) ? "stream" : "asset")) + (again ? `?${again}` : "");
}

/** Photos from the Google export: the sorted library and the flagged files waiting in `_review`. `Flagged.game` is the reason. */
export type Flagged = Clip & { rel: string; target: string };
export type Photos = { root: string; library: Clip[]; review: Flagged[]; /** names just this list */ mark?: string };
/** A fresh look at the folder. `had`: the list that is here already. Then only what is not as in it is sent. */
export const photos = (had?: Photos | null) => invoke<Photos | Few<Clip, Flagged> | null>("photos_scan", had?.mark ? { mark: had.mark } : {}).then((l) => (!l ? had! : "gone" in l ? patched(had!, l) : l));
export const photosCached = () => invoke<Photos | null>("photos_cached");
/** The last list of photos, kept while the app runs. Read in idle time after the start, so a big one does not land mid page change. */
export const heldPhotos: { list?: Photos | null } = {};
export async function readyPhotos() {
  if (onPhone()) { heldPhotos.list ??= await photosCached().catch(() => undefined); return; } // the phone link has no answer in pieces
  let all: Photos | null = null;
  for (;;) { // in pieces, as each answer is read in one go (photos_ready in photos.rs). Photos itself asks for all of it at once
    const p: Photos | null = await invoke<Photos | null>("photos_ready", { first: !all }).catch(() => null);
    if (heldPhotos.list !== undefined || !p) return; // the page was faster, or there is no list
    if (all) all.library.push(...p.library); else all = p;
    if (p.library.length < 400) break;
    await new Promise((r) => requestIdleCallback(r, { timeout: 200 }));
  }
  heldPhotos.list = all;
}
/** A 640 px JPEG preview (or, with `full`, a full size JPEG) that ffmpeg makes once and caches; w and h are its size. */
export type Preview = { path: string; w: number; h: number };
export const photoPreview = (path: string, key: string, full: boolean) => invoke<Preview>("photo_preview", { path, key, full });
/** The width / height of small pictures that are made already, 0 for one that is not. */
export const previewShapes = (keys: string[]) => invoke<number[]>("preview_shapes", { keys });
/** How long the films in Photos run, in seconds, by their key. */
export const photosLong = () => invoke<[string, number][]>("photos_long");
/** "Add photos" (photoadd.rs): each file is copied into the month it was taken. Tells how far it is with the event `photos-add`. */
export const photosAddPick = (folders: boolean) => inDialog(invoke<string[]>("photos_add_pick", { folders }));
export const photosAdd = (paths: string[], album: string, secret: boolean) => invoke<Added>("photos_add", { paths, album, secret });
export const photosAddStop = () => invoke<void>("photos_add_stop");
export const photosAddUndo = (undo: number) => invoke<void>("photos_add_undo", { undo });
/** He read what waited inside Private. */
export const photosAddHeard = () => invoke<void>("photos_add_heard");
/** Another day for photos of the library: their files go to its month. `back`, for Undo of one photo, is the path it had. */
export const photosDay = (paths: string[], day: string, back = "") => invoke<Dated>("photos_day", { paths, day, back });
export const photosAddDate = (undo: number, paths: string[], day: string) => invoke<Dated>("photos_add_date", { undo, paths, day });
/** Nobody looks at these any more: the ones that still wait for their turn are not made, and their promise fails with "taken back". */
export const previewsBack = (keys: string[]) => invoke<void>("previews_back", { keys }).catch(() => {});
/** Previews that only get sharper wait now: the laptop runs on its battery saver. */
export const previewsRest = () => invoke<boolean>("previews_rest").catch(() => true);
/** Keep moves the files back to their target path; otherwise they go to the bin. Returns the bin keys. */
export const photosReview = (rels: string[], keep: boolean) => invoke<string[]>("photos_review", { rels, keep }).then((k) => (keep ? k : went(rels, "photo")(k)));
/** The PIN-locked folder Photos\_private: photos, clips, screenshots and albums. Hiding works while it is locked; seeing and unhiding need the PIN, and stay open 5 minutes. */
/** `lock`: "off", the PIN only hides, "on", all is encrypted, "lost", only the rescue file opens it. `left` things are not encrypted yet, also said while it is shut. */
export type Private = { has_pin: boolean; open: boolean; lock: "off" | "on" | "lost"; left: number; why: string };
/** `out` are the things of a private album that are not hidden yet. */
export type PrivateAlbum = Album & { out: string[] };
/** What a hide or an unhide did: `left` says what stayed and why, "" when nothing did; `undo` takes it back. */
export type Done = { n: number; left: string; undo: number };
export const privateState = () => invoke<Private>("private_state").then((s) => ({ ...s, open: s.open && s.lock !== "lost" })); // a PIN that opens nothing shows nothing
/** Asks for a folder and gives the path of the rescue file, "" when none was chosen. The first time, all that is private is encrypted from then on. */
export const privateRescueSave = () => invoke<string>("private_rescue_save");
/** Asks for the rescue file and sets a new PIN with it. False when none was chosen. */
export const privateRescueUse = (pin: string) => invoke<boolean>("private_rescue_use", { pin });
export const privateSetPin = (old: string | null, pin: string) => invoke<void>("private_set_pin", { old, new: pin });
export const privateUnlock = (pin: string) => invoke<void>("private_unlock", { pin });
/** Locks the private photos, the documents and the private things of the Bin. Another one of them can stand beside the page that asks: it hears of it here. */
export const privateLock = () => { dispatchEvent(new Event("private-lock")); return invoke<void>("private_lock"); };
export const privateList = () => invoke<{ items: Clip[]; albums: PrivateAlbum[]; later: Later }>("private_list");
export const privateHide = (paths: string[]) => invoke<Done>("private_hide", { paths });
export const privateRestore = (paths: string[]) => invoke<Done>("private_restore", { paths });
export const privateUndo = (undo: number) => invoke<void>("private_undo", { undo });
export const privateAlbumHide = (name: string, rest: boolean) => invoke<Done>("private_album_hide", { name, rest });
export const privateAlbumShow = (name: string) => invoke<Done>("private_album_show", { name });
/** Only the album goes, never what is in it. */
export const privateAlbumDelete = (name: string) => invoke<Done>("private_album_delete", { name });
/** One change of a private album. Returns its name. */
export const privateAlbumEdit = (name: string, edit: { add: string[] } | { take: string[] } | { cover: string } | { rename: string }) => invoke<string>("private_album_edit", { name, edit });

/** Making files playable (ffmpeg, one at a time, in the background). `failed` and `done` are [file, message or new file] pairs. */
export type Convert = { busy: boolean; current: string; pct: number; queued: string[]; failed: [string, string][]; done: [string, string][] };
export const convertStart = (paths: string[]) => invoke<void>("convert_start", { paths });
/** One film, also one that only waits. All of them without a path. */
export const convertCancel = (path?: string) => invoke<void>("convert_cancel", { path: path ?? null });
export const convertStatus = () => invoke<Convert>("convert_status");

/** YouTube downloads (yt-dlp, one at a time, in the background). `failed` and `done` are [link, message or file] pairs. */
export type YouTube = { busy: boolean; current: string; title: string; pct: number; speed: string; eta: string; queued: string[]; failed: [string, string][]; done: [string, string][] };
export const ytStart = (link: string) => invoke<void>("yt_start", { link });
export const ytCancel = () => invoke<void>("yt_cancel");
/** A link that failed, seen or tried again. */
export const ytForget = (link: string) => invoke<void>("yt_forget", { link });
export const ytStatus = () => invoke<YouTube>("yt_status");

/** Albums are files in Life OS\photos\albums; `items` and `cover` are names as `relOf` gives them (album-logic.ts). */
export type Album = { name: string; cover: string; items: string[] };
export const albumsList = () => invoke<Album[]>("albums_list");
/** Adds photos, clips and screenshots; a new name makes the album. */
export const albumAdd = (name: string, rels: string[]) => invoke<void>("album_add", { name, rels });
export const albumTake = (name: string, rels: string[]) => invoke<void>("album_take", { name, rels });
export const albumCover = (name: string, rel: string) => invoke<void>("album_cover", { name, rel });
export const albumRename = (name: string, to: string) => invoke<string>("album_rename", { name, to });
/** Only the album goes to the bin, never what is in it. */
export const albumDelete = (name: string) => invoke<string>("album_delete", { name }).then(binned(name));
