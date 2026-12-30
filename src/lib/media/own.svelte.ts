// The one player of Life OS for your own songs. It lives here and not on a page, so it plays on when the page is left.
// Windows hears of it by the page's Media Session: the keys of the keyboard reach it that way. Its volume is only its own.
// No song that was heard is written down. The volume, Shuffle and Repeat are kept, and in this window which albums and playlists were opened last (`lately.ts`).
import { nextOf, orderWith, prevOf, type Player as Told, type Repeat } from "./play-logic";
import { url } from "./library";
import { Level } from "$lib/level";
import { DOWN, Swap, UP } from "$lib/soft";
import { shared } from "$lib/shell/keep.svelte";
import { heard } from "./lately";
import { keys } from "./keys.svelte";

export type Song = { path: string; title: string; artist: string; /** the song's own title, when you gave it another one */ was?: string; /** in a list of songs from many albums: the cover of its own */ cover?: string };
export type Album = { id: string; name: string; by: string; cover: string; /** the name of a cover that came from the web, "" for one out of the songs */ web?: string; songs: Song[] };

export const OWN = "life-os";
/** Stands at the end of the title we give Windows, a letter nobody sees: so the list of foreign players can leave our own songs out, and the cat
    dances to them (`src-tauri/src/music/now.rs`). */
const MARK = "\u2063";
const KEEP = "music.own";
/** So many songs in a row that cannot play end the list. */
const FAILS = 3;

class OwnPlayer {
  /** Something was chosen. */
  on = $state(false);
  /** The album or the playlist. */
  id = $state("");
  name = $state("");
  by = $state("");
  cover = $state("");
  songs = $state.raw<Song[]>([]);
  order = $state.raw<number[]>([]);
  at = $state(0);
  playing = $state(false);
  /** It was asked to play and no sound is there yet. */
  waiting = $state(false);
  pos = $state(0);
  len = $state(0);
  problem = $state("");
  shuffle = $state(false);
  repeat = $state<Repeat>("off");
  volume = $state(80);
  /** Runs when a sound begins here: the calm sound of Focus gives way. */
  onstart: () => void = () => {};
  #audio: HTMLAudioElement | undefined;
  #fails = 0;
  #level: Level | undefined; // over the volume that is set: 1, and 0 between two songs
  #swap = new Swap(); // from one song to another
  #hushed = false;
  /** So many of `songs` are the list itself, the ones after them were put in with "Play next". */
  #base = 0;
  /** The song of the list that played last, and how many that were put in still wait after the one that plays. */
  #last = 0;
  #wait = $state(0);

  constructor() {
    if (typeof localStorage === "undefined") return;
    try {
      const k = JSON.parse(localStorage.getItem(KEEP) ?? "{}");
      if (typeof k.volume === "number") this.volume = Math.min(100, Math.max(0, k.volume));
      this.shuffle = k.shuffle === true;
      if (["off", "all", "one"].includes(k.repeat)) this.repeat = k.repeat;
    } catch { /* as at first */ }
    // A film or a clip with sound begins: the music stops, and the keys of the keyboard belong to that.
    shared(() => document.addEventListener("play", (e) => { if (e.target instanceof HTMLVideoElement && !e.target.muted) { this.pause(); keys.free(); } }, true));
  }
  #keep() { try { localStorage.setItem(KEEP, JSON.stringify({ volume: this.volume, shuffle: this.shuffle, repeat: this.repeat })); } catch { /* full */ } }

  /** What comes after the song that plays, each with its place in the order. */
  get coming(): { at: number; song: Song }[] { return this.order.slice(this.at + 1, this.at + 13).map((i, n) => ({ at: this.at + 1 + n, song: this.songs[i] })); }
  get song(): Song | undefined { return this.songs[this.order[this.at]]; }
  /** The place in the song right now: `pos` is told only four times a second. */
  get time() { return this.#audio && this.on && !this.#swap.leaving ? this.#audio.currentTime : this.pos; }
  /** As the banner shows a player. None while nothing is chosen. */
  get told(): Told | undefined {
    if (!this.on) return;
    const more = this.songs.length > 1;
    return {
      id: OWN, app: "Your songs", title: this.song?.title ?? "", artist: this.song?.artist || this.by, album: this.name, cover: this.song?.cover ?? this.cover,
      playing: this.playing, pos: this.pos, len: this.len, at: 0, rate: 1, can: { play: true, pause: true, next: more, prev: true },
    };
  }

  // ---- What to play ----

  /** An album, from its first song or from the one that was pressed. `mixed`: shuffled, whatever the button says. */
  open(album: Album, from?: number, mixed = false) {
    if (!album.songs.length) return;
    const waits = this.on ? this.order.slice(this.at + 1, this.at + 1 + this.#wait).map((i) => this.songs[i]) : []; // another album does not take away what was put in
    if (mixed && !this.shuffle) { this.shuffle = true; this.#keep(); }
    Object.assign(this, { on: true, id: album.id, name: album.name, by: album.by, cover: album.cover, problem: "", pos: 0, len: 0 });
    this.songs = album.songs;
    const first = from ?? (this.shuffle ? Math.floor(Math.random() * album.songs.length) : 0);
    this.#base = album.songs.length;
    this.order = orderWith(this.#base, this.shuffle, first, first, []).order;
    this.#fails = 0;
    this.#wait = 0;
    this.#load(this.shuffle ? 0 : first);
    this.#put(waits);
    heard(album.id);
  }
  /** These come right after the song that plays, behind others that were put in before. With nothing chosen they begin. */
  /** The song has another name now, also while it plays. */
  named(path: string, title: string) { if (this.songs.some((s) => s.path === path)) this.songs = this.songs.map((s) => (s.path === path ? { ...s, title } : s)); }
  playNext(songs: Song[]) { if (this.on) this.#put(songs); else this.open({ id: "next", name: "Your songs", by: "", cover: "", songs }); }
  #put(songs: Song[]) {
    if (!songs.length) return;
    const to = this.at + 1 + this.#wait, from = this.songs.length;
    this.songs = [...this.songs, ...songs];
    this.order = [...this.order.slice(0, to), ...songs.map((_, i) => from + i), ...this.order.slice(to)];
    this.#wait += songs.length;
    if (this.playing) keys.take(this); // the key for the next song wakes
  }
  /** Goes on with one of those that come. */
  jump(at: number) { if (this.on && this.order[at] !== undefined) this.#load(at); }
  /** Is it this album or this playlist that is in the player? */
  has(id: string) { return this.on && this.id === id; }

  // ---- The buttons ----

  play() {
    if (!this.on) return;
    const a = this.#sound();
    this.problem = "";
    this.playing = this.waiting = true;
    this.onstart();
    keys.take(this);
    if (!a.getAttribute("src")) return this.#load(this.at);
    this.#go(a);
  }
  pause() {
    if (!this.playing) return;
    this.#quiet();
    this.#audio?.pause();
    this.#settle();
  }
  toggle() { if (this.playing) this.pause(); else this.play(); }
  /** Silent at once, while Jarvis listens. Gives what lets it go on, which does nothing when it was paused or stopped meanwhile. */
  hush() {
    if (!this.playing) return () => {};
    this.#hushed = true;
    this.#audio?.pause();
    this.#settle();
    return () => { this.#hushed = false; if (this.playing) this.play(); };
  }
  next(pressed = true) {
    const to = nextOf(this.songs.length, this.at, this.repeat, pressed);
    if (to >= 0) {
      if (to > this.at || this.repeat === "one") return this.#load(to);
      this.#plain(); // round again: only the list itself
      return this.#load(0);
    }
    this.#quiet(); // the end of the list: it stands at the first song again
    this.#plain();
    this.at = 0;
    this.#let();
  }
  /** Takes out what was put in. */
  #plain() { this.order = this.order.filter((i) => i < this.#base); this.songs = this.songs.slice(0, this.#base); this.#wait = 0; this.#last = this.order[0] ?? 0; }
  prev() {
    if (this.pos > 3 || this.songs.length < 2) return this.seek(0);
    this.#load(prevOf(this.songs.length, this.at, this.repeat));
  }
  seek(to: number) { if (this.#audio && this.on) { if (this.#swap.leaving) { this.#settle(); this.#go(this.#audio); } this.#audio.currentTime = to; this.pos = to; } }
  setVolume(v: number) { this.volume = v; if (this.#audio) this.#audio.volume = v / 100; this.#keep(); }
  /** The song that plays goes on, the ones after it get another order. */
  setShuffle(on: boolean) {
    const now = this.order[this.at] ?? 0;
    this.shuffle = on;
    ({ order: this.order, at: this.at } = orderWith(this.#base, on, now < this.#base ? now : this.#last, now, this.order.slice(this.at + 1, this.at + 1 + this.#wait)));
    this.#keep();
  }
  turnRepeat() { this.repeat = ({ off: "all", all: "one", one: "off" } as const)[this.repeat]; this.#keep(); }

  // ---- The sound ----

  #load(at: number) {
    const a = this.#sound(), song = this.songs[this.order[at]], sounds = !a.paused && !a.ended && !a.error && !!a.getAttribute("src");
    if (!song) return;
    if (at !== this.at) this.#wait = at > this.at ? Math.max(0, this.at + this.#wait - at) : 0;
    if (this.order[at] < this.#base) this.#last = this.order[at];
    Object.assign(this, { at, pos: 0, len: 0, problem: this.#fails ? this.problem : "" });
    this.playing = this.waiting = true;
    this.onstart();
    keys.take(this);
    // The name of the next one stands there at once. Its sound comes when the old one has gone down.
    if (sounds) return this.#swap.change(() => this.#level?.to(0, DOWN), () => { a.src = url(this.song!.path); this.#go(a); });
    this.#settle(false);
    a.src = url(song.path);
    this.#go(a);
  }
  /** Ends a change at once: the next song is in the player, and does not play yet. */
  #settle(change = true) {
    const { leaving } = this.#swap;
    this.#swap.cut();
    this.#level?.to(1, 0);
    if (change && leaving && this.#audio && this.song) this.#audio.src = url(this.song.path);
  }
  /** What is wrong with the sound comes as `error`. Here only: the window wants a press first. */
  #go(a: HTMLAudioElement) { a.play().catch((e) => { if (e?.name === "NotAllowedError") this.#quiet(); }); }
  #quiet() { this.playing = this.waiting = false; this.#state(); }
  /** Lets go of the file: nothing more is read. */
  #let() { this.#settle(false); const a = this.#audio; if (a?.getAttribute("src")) { a.removeAttribute("src"); a.load(); } this.pos = this.len = 0; }
  #failed() {
    if (++this.#fails >= Math.min(FAILS, this.songs.length)) {
      this.#quiet();
      this.#let();
      this.problem = this.songs.length > 1 ? "These songs cannot play. Is their folder still there?" : "This song cannot play. Is its folder still there?";
    } else {
      const last = nextOf(this.songs.length, this.at, this.repeat, true) < 0;
      this.problem = `${this.song?.title} cannot play${last ? "" : ", so the next song came"}.`;
      this.next();
    }
  }
  #sound() {
    if (this.#audio) return this.#audio;
    const a = shared(() => new Audio());
    a.preload = "auto";
    this.#level = new Level(a, 1, "playback");
    a.volume = this.volume / 100;
    a.addEventListener("playing", () => { if (this.#swap.leaving) return; this.#level?.to(1, UP); this.waiting = false; this.#fails = 0; });
    a.addEventListener("waiting", () => { if (this.playing && !this.#swap.leaving) this.waiting = true; });
    a.addEventListener("timeupdate", () => { if (a.getAttribute("src") && !this.#swap.leaving) { this.pos = a.currentTime; if (this.problem && a.currentTime > 6) this.problem = ""; } });
    a.addEventListener("durationchange", () => { if (!this.#swap.leaving) this.len = Number.isFinite(a.duration) ? a.duration : 0; });
    const old = () => { if (!this.#swap.leaving) return false; this.#settle(); this.#go(a); return true; }; // the one that goes ended by itself meanwhile
    a.addEventListener("ended", () => { if (!old()) this.next(false); });
    a.addEventListener("pause", () => { if (this.playing && !this.#hushed && !a.ended && a.paused && a.getAttribute("src")) this.#quiet(); }); // Windows stopped it, such as headphones that left
    a.addEventListener("error", () => { if (a.getAttribute("src") && this.playing && old()) return; if (a.getAttribute("src") && this.playing) this.#failed(); });
    return (this.#audio = a);
  }

  // ---- The keys of the keyboard ----

  about() {
    const t = this.told;
    return { title: (t?.title ?? "") + MARK, artist: t?.artist, album: t?.album, artwork: t?.cover ? [{ src: url(t.cover) }] : [] };
  }
  more() {
    return {
      previoustrack: () => this.prev(),
      ...(this.songs.length > 1 && { nexttrack: () => this.next() }),
      seekto: (d: MediaSessionActionDetails) => { if (d.seekTime !== undefined) this.seek(d.seekTime); },
    };
  }
  #state() { keys.state(this); }
}
export const player = new OwnPlayer();
