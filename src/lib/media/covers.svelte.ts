// Pictures for titles, shared by every page: loaded once, the one picker that changes them, and the ones Life OS picks by itself.
import { moving, whenStill } from "$lib/motion";
import { invoke } from "@tauri-apps/api/core";
import { undo } from "$lib/undo.svelte";
import { onPhone } from "$lib/phone";
import { url } from "./library";
import { slug, clean, lies, restFor } from "./cover-logic";
import { sameOr } from "$lib/remember";

/** `off` titles never get a picture by themselves: the user took it off. */
export type Art = { poster: string; wide: string; v: number; off: boolean };
export type Hit = { small: string; full: string; title: string; site: string; w: number; h: number; /** of this very title */ sure: boolean };

// `now` holds the picture just chosen, by slot, shown until its file is on disk. The old one stays in `map`, so a failed save shows it again.
const store = $state<{ now: Record<string, string>; ready: boolean; known: boolean }>({ now: {}, ready: false, known: false });
let map = $state.raw<Record<string, Art>>({});
let asked = false;

/** One reading at a time: a change that comes during one is read right after it, and the last answer always is the newest. */
let reading: Promise<void> | undefined, again = false;
export function loadCovers(): Promise<void> {
  if (reading) { again = true; return reading; }
  return (reading = (async () => {
    do {
      again = false;
      try { map = sameOr(map, await invoke<Record<string, Art>>("covers_list")); store.ready = true; } catch { /* no pictures yet */ }
      store.known = true;
    } while (again);
    reading = undefined;
  })());
}
const src = (path: string, v: number) => (path ? `${url(path)}${path.startsWith("data:") ? "" : `?v=${v}`}` : "");
const slot = (title: string, wide: boolean) => slug(title) + (wide ? ".wide" : "");

function art(title: string) {
  if (!asked) { asked = true; loadCovers(); }
  return map[slug(title)];
}
/** The poster for a title, or its wide picture when it has only that; "" for none. */
export function posterOf(title: string) { const a = art(title); return store.now[slot(title, false)] || (a ? src(a.poster || a.wide, a.v) : ""); }
/** The wide (16:9) picture for a title; "" for none. */
export function wideOf(title: string) { const a = art(title); return store.now[slot(title, true)] || (a ? src(a.wide, a.v) : ""); }
/** Whether the list of saved pictures is here yet. */
export const coversReady = () => store.ready;
/** The same, or the list could not be read: nothing more to wait for, a title without a picture shows its letter. */
export function coversKnown() { if (!asked) { asked = true; loadCovers(); } return store.known; }
export function has(title: string, wide: boolean) { const a = art(title); return !!(wide ? a?.wide : a?.poster); }

// A game's name has other marks on another page: `Baldurs Gate 3` is `Baldur's Gate 3`. So a game is looked up by its letters alone.
const letters = (s: string) => s.replace(/\.wide$/, "").replaceAll("-", "");
const byLetters = $derived(new Map([...Object.keys(map), ...Object.keys(store.now)].map((s) => [letters(s), s.replace(/\.wide$/, "")])));
/** The art of a game that has more than one name (`gameNames`), as the user chose it on any page. `home` is the title it is kept under,
    `off` says that none may come by itself. */
export function gameArt(names: string[]): { wide: string; poster: string; home: string; off: boolean } {
  if (!asked) { asked = true; loadCovers(); }
  const kept = names.flatMap((n) => { const s = byLetters.get(letters(slug(n))); return s ? [{ home: s === slug(n) ? n : s, s }] : []; });
  const of = (wide: boolean) => { for (const { s } of kept) { const a = map[s], u = store.now[s + (wide ? ".wide" : "")] || (a ? src(wide ? a.wide : a.poster, a.v) : ""); if (u) return u; } return ""; };
  return { wide: of(true), poster: of(false), home: kept[0]?.home ?? names[0], off: kept.some(({ s }) => map[s]?.off) };
}

/** The title the picker is open for. `kind` (movie, anime, manga…) sharpens the search. `name` is what it says and looks for, when the picture is kept under another title. */
export const picker = $state<{ open: { title: string; kind: string; wide: boolean; name: string } | null }>({ open: null });
export function pickCover(title: string, kind = "", wide = false, name = title) { if (!onPhone()) picker.open = { title, kind, wide: wide || lies(kind), name }; }

/** `best` is the one that is sure to be of this very title. `all` says that every source answered: with no `best` there is none. */
export const coverSearch = (title: string, kind: string, wide: boolean) => invoke<{ hits: Hit[]; best: Hit | null; all: boolean }>("cover_search", { title, kind, wide });
/** A recipe that got a new name keeps its picture. A paired phone may not move files: then the picture stays with the old name. Returns why it failed, else "". */
export async function coverMove(from: string, to: string) {
  try { await invoke("cover_move", { from: slug(from), to: slug(to) }); await loadCovers(); return ""; } catch (e) { return String(e); }
}
/** The sources of free words, in the order of the picker. Brave takes the words as they stand in the field. `kind` is "" for words of the user's own, else the words are a title. */
export const WEB = ["brave", "wallhaven", "commons", "openverse"];
export const coverWeb = (source: string, words: string, kind: string, wide: boolean) => invoke<Hit[]>("cover_web", { source, words, kind, wide });
export const coverThumb = (url: string) => invoke<string>("cover_thumb", { url });

// ---- Saving behind the page ----

const line: Record<string, Promise<unknown>> = {}; // saves of one picture go one after the other, so the last choice wins
/** Shows `show` at once and saves behind it. On a failure the old picture is back, and the bar at the bottom says so. */
async function put(title: string, wide: boolean, show: string, save: () => Promise<unknown>) {
  const key = slot(title, wide);
  if (show) store.now[key] = show;
  const mine = (line[key] ?? Promise.resolve()).catch(() => {}).then(save);
  line[key] = mine;
  try { await mine; await loadCovers(); }
  catch (e) { undo.problem = `The picture for ${title} was not saved. ${e}`; }
  if (line[key] === mine) { delete line[key]; delete store.now[key]; }
}
/** `show` is the preview already on screen; "" for a pasted link, which shows once it is saved. */
export const coverSave = (title: string, wide: boolean, link: string, backup = "", show = "") =>
  put(title, wide, show, () => invoke<string>("cover_save", { slug: slug(title), wide, url: link, backup }));
export async function coverPaste(title: string, wide: boolean, file: File) {
  const show = URL.createObjectURL(file);
  await put(title, wide, show, async () => invoke<string>("cover_save_bytes", new Uint8Array(await file.arrayBuffer()), { headers: { slug: encodeURIComponent(slug(title)), wide: wide ? "1" : "0" } }));
  setTimeout(() => URL.revokeObjectURL(show), 5000); // the saved file has taken its place by then
}
export async function coverRemove(title: string, wide: boolean) {
  await invoke<void>("cover_remove", { slug: slug(title), wide });
  await loadCovers();
}

// ---- Covers that come by themselves ----
// Steam's own picture for a game it knows, else the sure one of the search. A wrong picture is worse than none.

// Titles from the For you shelves: their covers stay in this PC's cache, out of OneDrive, until he plans one.
const looseOnes = new Set<string>();
export const loose = (title: string) => { looseOnes.add(slug(title)); };
/** He chose the title: its cover joins the kept ones. */
export async function keepCover(title: string) {
  const s = slug(title);
  looseOnes.delete(s);
  try { await invoke("cover_keep", { slug: s }); await loadCovers(); } catch { /* the plan looks for one by itself */ }
}

type Job = { title: string; kind: string; steam: string; /** a game by its names, and only when the match is sure */ names?: string[]; /** the 16:9 one */ wide?: boolean; tries?: number };
const wanted = new Set<string>(); // asked for once per window, so an offline PC does not search in circles
const jobs: Job[] = [];
let running = 0;
const idle = () => new Promise<void>((ok) => requestIdleCallback(() => ok(), { timeout: 4000 }));

/** Called by every cover on screen that has no picture. Two at a time, and only while the page is idle. */
export function want(title: string, kind: string, steam = "") {
  const s = slug(title), a = art(title);
  if (!kind || !s || !store.ready || a?.poster || a?.wide || a?.off || store.now[s] || wanted.has(s) || (!steam && waits(s))) return;
  wanted.add(s);
  jobs.push({ title, kind, steam });
  next();
}
/** The wide picture of a film, a series or an anime, for the top of the page. The poster comes first: a title with only a wide one shows that everywhere. */
export function wantWide(title: string, kind: string) {
  const s = slug(title), w = `${s}.wide`, a = art(title);
  if (!["movie", "series", "anime"].includes(kind) || !s || !store.ready || a?.wide || a?.off || store.now[w] || wanted.has(w) || waits(w) || (!a?.poster && !waits(s))) return;
  wanted.add(w);
  jobs.unshift({ title, kind, steam: "", wide: true }); // it is the largest thing on the page
  next();
}
/** The games of the Games page, as soon as they are known and before the page opens: one of Steam's without a picture had it come only then. */
export async function wantGames(games: { name: string; art: string | null; source: string; id: string }[]) {
  if (!store.ready) { asked = true; await loadCovers(); }
  for (const g of games) if (!g.art) want(g.name, "game", g.source === "steam" ? g.id : "");
}
// When nothing sure was found for a title: it looks again a month later. The marks of before, `covers.looked`, came from a search that did not know Wallhaven.
const NONE = "covers.sought", AGAIN = 30 * 864e5;
try { localStorage.removeItem("covers.looked"); } catch { /* no storage, no marks */ }
const none = (): Record<string, number> => { try { return JSON.parse(localStorage.getItem(NONE) ?? "{}") ?? {}; } catch { return {}; } };
const waits = (s: string) => Date.now() - (none()[s] ?? 0) < AGAIN;
const nothing = (s: string) => localStorage.setItem(NONE, JSON.stringify({ ...none(), [s]: Date.now() }));
/** With a new source every title is looked for again. */
export const seekAgain = () => { localStorage.removeItem(NONE); wanted.clear(); };
/** A folder of clips lies, so it wants the wide picture of its game. Steam's own comes by itself, beside the poster or together with it.
    A game that Steam does not know gets the wide picture of its tag on Wallhaven, or what Brave has with its exact name, else the poster of its Wikipedia page. All are kept under the game's full name,
    so the Games page has them too. When neither is sure, the folder keeps its poster, else a frame of a clip. */
export function wantGame(names: string[]) {
  const a = gameArt(names), s = slug(a.home);
  if (!s || !store.ready || a.wide || a.off || wanted.has(s) || waits(s)) return;
  wanted.add(s);
  jobs.push({ title: names[0], kind: "game", steam: "", names });
  next();
}
async function findGame(names: string[]) {
  const s = slug(gameArt(names).home);
  for (const title of names) {
    const id = await invoke<string | null>("cover_steam", { title });
    if (!id) continue;
    await invoke("cover_steam_art", { slug: s, id, loose: false });
    await loadCovers();
    if (gameArt(names).wide) return;
  }
  for (const title of names) if (await take(s, title, "game", true)) return;
  if (!gameArt(names).poster && await take(s, names[0], "game", false)) return;
  nothing(s);
}
/** Saves the sure picture of the search, if there is one. It never replaces a picture (`auto`). */
async function take(s: string, title: string, kind: string, wide: boolean) {
  const { best, all } = await coverSearch(clean(title), kind, wide);
  if (best) { await invoke("cover_save", { slug: s, wide, url: best.full, backup: best.small, auto: true, loose: !wide && looseOnes.has(s) }); await loadCovers(); return true; }
  if (!all) throw "A source needs a short rest.";
  return false;
}
/** Takes the sure picture of the search. A mark is made only when every source has answered. */
async function search(s: string, title: string, kind: string) { if (!(await take(s, title, kind, false))) nothing(s); }
function next() {
  if (moving()) return void whenStill(next); // no new picture is asked for or saved while a page changes
  while (running < 2 && jobs.length) {
    const j = jobs.shift()!;
    running++;
    find(j).catch((e) => { // no internet: the letter stays, the next start tries again
      const ms = restFor(e, (j.tries = (j.tries ?? 0) + 1));
      if (ms) setTimeout(() => { jobs.push(j); next(); }, ms);
    }).finally(() => { running--; next(); });
  }
}
async function find(j: Job) {
  await idle();
  if (j.names) return findGame(j.names);
  const s = slug(j.title);
  if (j.wide) { if (!(await take(s, j.title, j.kind, true))) nothing(`${s}.wide`); return; }
  if (j.kind === "game") {
    const id = j.steam || (await invoke<string | null>("cover_steam", { title: j.title }).catch(() => null));
    // never a search by name for a game Steam knows: it gave other games' covers
    if (id) { await invoke("cover_steam_art", { slug: s, id, loose: looseOnes.has(s) }); return loadCovers(); }
  }
  await search(s, j.title, j.kind);
}
