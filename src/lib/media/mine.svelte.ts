// Your playlists, links and albums for Music. Two pages that ask at one time read once.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { onPhone } from "$lib/phone";
import { sameOr } from "$lib/remember";
import { offerBack } from "$lib/undo.svelte";
import { player, type Album, type Song } from "./own.svelte";
import { coversOf, fileOf, indexOf, isLiked, LIKED, linesOf, titleKey, type Item, type Own, type Playlist, type Track } from "./playlist-logic";

export type Link = { line: number; raw: string; name: string; url: string; service: string; art: string; plain: boolean };
export type Lists = { links: Link[] };
export type Shelf = { folders: number; gone: string[]; albums: Album[]; all: number; left: number };
export type Folders = { chosen: { path: string; there: boolean }[]; first: string };
/** A list from elsewhere, before it is a playlist here. */
export type Brought = { name: string; from: string; songs: Track[] };
export const listId = (id: string) => `list:${id}`;

class Mine {
  lists = $state.raw<Lists>();
  shelf = $state.raw<Shelf>();
  playlists = $state.raw<Playlist[]>();
  readonly own = $derived(indexOf(this.shelf?.albums ?? []));
  /** Songs that wait to be read, and how many there are, while a first look goes on. */
  reads = $state<{ done: number; all: number }>();
  problem = $state("");
  /** What the last change has to say, when nothing went wrong. */
  note = $state("");
  #lists: Promise<void> | undefined;
  #shelf: Promise<void> | undefined;
  #plays: Promise<void> | undefined;
  #last: Promise<unknown> = Promise.resolve(); // changes of the file go one after another
  #asked = new Set<string>(); // links whose picture was asked for since the start

  /** What was read again takes only its own complaint away. */
  #told(bad: string, what: "lists" | "shelf" | "playlists") { if (this.#bad[what] && this.problem === this.#bad[what]) this.problem = ""; if ((this.#bad[what] = bad)) this.problem = bad; }
  #bad = { lists: "", shelf: "", playlists: "" };

  /** `pictures`: also ask the services for the ones that are missing. */
  loadLists(pictures = false) {
    return (this.#lists ??= ask<Lists>("music_lists").then((l) => { this.lists = sameOr(this.lists, l); this.#told("", "lists"); if (pictures) this.#pictures(); }, (e) => this.#told(String(e), "lists")).finally(() => (this.#lists = undefined)));
  }
  loadPlaylists() { return (this.#plays ??= ask<Playlist[]>("music_playlists").then((l) => { this.playlists = sameOr(this.playlists, l); this.#told("", "playlists"); }, (e) => this.#told(String(e), "playlists")).finally(() => (this.#plays = undefined))); }
  loadSongs() { return (this.#shelf ??= this.#read().then(() => this.#told("", "shelf"), (e) => this.#told(String(e), "shelf")).finally(() => { this.#shelf = undefined; this.reads = undefined; })); }
  async #read() {
    for (let stuck = 0, last = -1; ; ) {
      const s = await ask<Shelf>("music_songs");
      if (!s.left) { this.shelf = sameOr(this.shelf, s); return; }
      this.reads = { done: s.all - s.left, all: s.all };
      if (s.left === last && ++stuck > 5) { this.shelf = s; return; }
      last = s.left;
    }
  }
  /** Every song as one list. */
  get every(): Album { return everyOf(this.shelf?.albums ?? []); }

  /** One change after another, each on the lines as they are then. True when the file has it. */
  change(url: string, go: (at: Link, all: Link[]) => Promise<unknown>) {
    const run = this.#last.then(async () => {
      this.problem = "";
      const all = this.lists?.links ?? [], at = all.find((x) => x.url === url);
      if (!at) return false;
      const err = await go(at, all).then(() => "", String);
      await this.loadLists();
      if (err) this.problem = err;
      return !err;
    });
    this.#last = run.catch(() => {});
    return run;
  }
  rename(url: string, name: string) { return this.change(url, (x) => invoke("music_rename", { line: x.line, raw: x.raw, name })); }
  move(url: string, by: number) {
    return this.change(url, async (x, all) => { const to = all[all.indexOf(x) + by]; if (to) await invoke("music_move", { line: x.line, raw: x.raw, to: to.line, toRaw: to.raw }); });
  }
  remove(url: string) {
    return this.change(url, async (x) => { const kept = await invoke<string>("music_remove", { line: x.line, raw: x.raw }); offerBack("Removed", x.name, () => invoke("bin_restore", { kept })); });
  }

  // ---- Playlists ----

  /** The songs of a playlist with their files, and as an album that the player takes: only what is here can play. */
  filesOf(l: Playlist): (Own | undefined)[] { return l.songs.map((s) => fileOf(s, this.own)); }
  albumOf(l: Playlist, files = this.filesOf(l)): Album {
    return { id: listId(l.id), name: l.name, by: "", cover: coversOf(files)[0] ?? "", songs: files.flatMap((f): Song[] => (f ? [{ path: f.path, title: f.title, artist: f.artist, cover: f.cover }] : [])) };
  }
  /** Another name for one of your songs, "" for its own again. The file stays as it is. True when it is kept. */
  async renameSong(path: string, name: string, back = false): Promise<boolean> {
    const s = this.own.all.find((x) => x.path === path);
    this.problem = "";
    try { await invoke("music_song_name", { song: path, name }); } catch (e) { this.problem = String(e); return false; }
    await this.loadSongs();
    const now = this.own.all.find((x) => x.path === path)?.title ?? name;
    player.named(path, now);
    if (s && !back) offerBack("Renamed to", now, async () => { if (!(await this.renameSong(path, s.was ? s.title : "", true))) throw this.problem; });
    return true;
  }
  /** One write after another. The page reads again after each, and what went wrong stands on it. */
  #write<T>(go: () => Promise<T>): Promise<T | undefined> {
    const run = this.#last.then(async () => {
      this.problem = this.note = "";
      let bad = "";
      const got = await go().catch((e) => { bad = String(e); return undefined; });
      await this.loadPlaylists();
      if (bad) this.problem = bad;
      return got;
    });
    this.#last = run.catch(() => {});
    return run;
  }
  /** Gives the id of the new playlist, nothing when it was not made. */
  make(name: string, songs: Track[] = [], from = "") { songs = songs.map((s) => this.#own(s)); return this.#write(() => invoke<string>("music_playlist_make", { name, songs, from })); }
  /** Several at once, from a file. */
  async makeAll(all: Brought[]) {
    const ids: string[] = [];
    for (const b of all) { const id = await this.make(b.name, b.songs, b.from); if (id === undefined) break; ids.push(id); }
    if (ids.length) offerBack("Added", `${ids.length} ${ids.length === 1 ? "playlist" : "playlists"}`, () => this.#write(async () => { for (const id of ids) await invoke("music_playlist_delete", { id }); }));
    return ids.length === all.length;
  }
  /** Says how many came in. Those that are in it already stay as they are. */
  addTo(id: string, songs: Track[]) {
    const name = this.playlists?.find((l) => l.id === id)?.name ?? "";
    songs = songs.map((s) => this.#own(s));
    return this.#write(async () => {
      const { lines, had } = await invoke<{ lines: string[]; had: number }>("music_playlist_add", { id, songs });
      if (lines.length) offerBack(lines.length === 1 ? "Added to" : `Added ${lines.length} songs to`, name, () => this.#write(() => invoke("music_playlist_out", { id, gone: lines })));
      else if (had) this.note = `${had === 1 ? "This song is" : "These songs are"} in ${name} already.`;
      return lines.length;
    });
  }
  // ---- The heart ----

  #hearts = $state.raw<Record<string, boolean>>({}); // pressed, and not in the file yet
  readonly #liked = $derived(this.playlists?.find(isLiked));
  #key(t: Track) { return `${titleKey(t.title)} ${t.artist}`; }
  /** As the playlists know it: a song that has another name here stands there by its own. */
  #own<T extends Track>(t: T): T { const f = fileOf(t, this.own); return f?.was && titleKey(f.title) === titleKey(t.title) ? { ...t, title: f.was } : t; }
  likes(t: Track) { t = this.#own(t); return this.#hearts[this.#key(t)] ?? linesOf(this.#liked?.songs ?? [], t).length > 0; }
  /** Puts a song into the playlist "Liked songs", which comes with the first one, or takes it out. The heart shows it at once. */
  async like(t: Track, on = !this.likes(t)) {
    t = this.#own(t);
    const key = this.#key(t);
    this.#hearts = { ...this.#hearts, [key]: on };
    await this.#write(async () => {
      const l = this.#liked; // as the file is when its turn comes
      if (on && !l) await invoke("music_playlist_make", { name: LIKED, songs: [t], from: "" });
      else if (on) await invoke("music_playlist_add", { id: l!.id, songs: [t] });
      else for (const s of linesOf(l?.songs ?? [], t).reverse()) { // from the last line up, so the lines above keep their numbers
        const kept = await invoke<string>("music_playlist_take", { id: l!.id, line: s.line, raw: s.raw });
        offerBack("Removed", s.title, () => this.#write(() => invoke("bin_restore", { kept })));
      }
    });
    if (this.#hearts[key] !== on) return; // pressed again meanwhile
    const { [key]: _, ...rest } = this.#hearts;
    this.#hearts = rest;
  }
  renameList(id: string, name: string) { return this.#write(async () => { await invoke("music_playlist_rename", { id, name }); return true; }); }
  /** The line is looked up when its turn comes: a write before it may have moved it. */
  #line(id: string, raw: string) { const songs = this.playlists?.find((l) => l.id === id)?.songs ?? [], i = songs.findIndex((s) => s.raw === raw); if (i < 0) throw "The file changed meanwhile. Look again."; return { songs, i, line: songs[i].line }; }
  moveSong(id: string, s: Item, by: number) {
    return this.#write(async () => { const { songs, i, line } = this.#line(id, s.raw), to = songs[Math.max(0, Math.min(songs.length - 1, i + by))]; if (to !== songs[i]) await invoke("music_playlist_move", { id, line, raw: s.raw, to: to.line, toRaw: to.raw }); });
  }
  takeSong(id: string, s: Item) {
    return this.#write(async () => { const { line } = this.#line(id, s.raw), kept = await invoke<string>("music_playlist_take", { id, line, raw: s.raw }); offerBack("Removed", s.title, () => this.#write(() => invoke("bin_restore", { kept }))); });
  }
  deleteList(l: Playlist) {
    return this.#write(async () => { const kept = await invoke<string>("music_playlist_delete", { id: l.id }); offerBack("Deleted", l.name, () => this.#write(() => invoke("bin_restore", { kept }))); return true; });
  }

  /** The picture of each link that has none yet, one at a time. */
  async #pictures() {
    if (onPhone()) return; // the laptop asks for them
    for (const l of this.lists?.links ?? []) {
      if (l.art || l.plain || this.#asked.has(l.url)) continue;
      this.#asked.add(l.url);
      const art = await invoke<string>("music_start_picture", { url: l.url }).catch(() => "");
      if (art && this.lists) this.lists = { ...this.lists, links: this.lists.links.map((x) => (x.url === l.url ? { ...x, art } : x)) };
    }
  }
}
/** All the songs of some albums as one album. Its id is "", which no album has. */
export const everyOf = (albums: Album[]): Album => ({ id: "", name: "All songs", by: "", cover: "", songs: albums.flatMap((a): Song[] => a.songs.map((s) => ({ ...s, cover: a.cover }))) });
export const mine = new Mine();
