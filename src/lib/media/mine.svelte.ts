// Your links, stations and albums, for Media > Music and for the sound of Focus. Two pages that ask at one time read once.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { onPhone } from "$lib/phone";
import { sameOr } from "$lib/remember";
import { offerBack } from "$lib/undo.svelte";
import type { Album, Song, Station } from "./own.svelte";

export type Link = { line: number; raw: string; name: string; url: string; service: string; art: string; plain: boolean };
export type Lists = { links: Link[]; stations: Station[] };
export type Shelf = { folders: number; gone: string[]; albums: Album[]; all: number; left: number };
export type Folders = { chosen: { path: string; there: boolean }[]; first: string };
export type Row = { line: number; raw: string; name: string; url: string };

class Mine {
  lists = $state.raw<Lists>();
  shelf = $state.raw<Shelf>();
  /** Songs that wait to be read, and how many there are, while a first look goes on. */
  reads = $state<{ done: number; all: number }>();
  problem = $state("");
  #lists: Promise<void> | undefined;
  #shelf: Promise<void> | undefined;
  #last: Promise<unknown> = Promise.resolve(); // changes of the file go one after another
  #asked = new Set<string>(); // links whose picture was asked for since the start

  /** `pictures`: also ask the services for the ones that are missing. */
  loadLists(pictures = false) {
    return (this.#lists ??= ask<Lists>("music_lists").then((l) => { this.lists = sameOr(this.lists, l); if (pictures) this.#pictures(); }, (e) => { this.problem = String(e); }).finally(() => (this.#lists = undefined)));
  }
  loadSongs() { return (this.#shelf ??= this.#read().catch((e) => { this.problem = String(e); }).finally(() => { this.#shelf = undefined; this.reads = undefined; })); }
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
  change(url: string, kind: keyof Lists, go: (at: Row, all: Row[]) => Promise<unknown>) {
    const run = this.#last.then(async () => {
      this.problem = "";
      const all: Row[] = this.lists?.[kind] ?? [], at = all.find((x) => x.url === url);
      if (!at) return false;
      const err = await go(at, all).then(() => "", String);
      await this.loadLists();
      if (err) this.problem = err;
      return !err;
    });
    this.#last = run.catch(() => {});
    return run;
  }
  rename(url: string, kind: keyof Lists, name: string) { return this.change(url, kind, (x) => invoke("music_rename", { line: x.line, raw: x.raw, name })); }
  move(url: string, kind: keyof Lists, by: number) {
    return this.change(url, kind, async (x, all) => { const to = all[all.indexOf(x) + by]; if (to) await invoke("music_move", { line: x.line, raw: x.raw, to: to.line, toRaw: to.raw }); });
  }
  remove(url: string, kind: keyof Lists) {
    return this.change(url, kind, async (x) => { const kept = await invoke<string>("music_remove", { line: x.line, raw: x.raw }); offerBack("Removed", x.name, () => invoke("bin_restore", { kept })); });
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
export const everyOf = (albums: Album[]): Album => ({ id: "", name: "All songs", by: "", cover: "", songs: albums.flatMap((a): Song[] => a.songs) });
export const mine = new Mine();
