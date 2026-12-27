// The one player of Life OS for your own songs and for web radio. It lives here and not on a page, so it plays on when the page is left.
// Windows hears of it by the page's Media Session: the keys of the keyboard reach it that way. Its volume is only its own.
// Nothing that was heard is written down. Only the volume, Shuffle and Repeat are kept.
import { nextOf, orderOf, prevOf, type Player as Told, type Repeat } from "./play-logic";
import { url } from "./library";
import { shared } from "$lib/shell/keep.svelte";

export type Song = { path: string; title: string; artist: string };
export type Album = { id: string; name: string; by: string; cover: string; songs: Song[] };
export type Station = { line: number; raw: string; name: string; url: string; country: string; kind: string };

export const OWN = "life-os";
/** Stands at the end of the title we give Windows, a letter nobody sees: so the list of foreign players can leave our own sound out (`src-tauri/src/music/now.rs`). */
const MARK = "\u2063";
const KEEP = "music.own";
/** A station that gives no sound for so long is silent, and as many songs in a row that cannot play end the list. */
const SILENT = 15_000, FAILS = 3;
/** Six seconds of nothing, as a small WAV. Windows gives its keys only to a page with a sound of more than five. */
function silence() {
  const n = 48_000, d = new DataView(new ArrayBuffer(44 + n)), word = (at: number, w: string) => [...w].forEach((c, i) => d.setUint8(at + i, c.charCodeAt(0)));
  word(0, "RIFF"); d.setUint32(4, 36 + n, true); word(8, "WAVEfmt "); d.setUint32(16, 16, true); d.setUint16(20, 1, true); d.setUint16(22, 1, true);
  d.setUint32(24, 8000, true); d.setUint32(28, 8000, true); d.setUint16(32, 1, true); d.setUint16(34, 8, true); word(36, "data"); d.setUint32(40, n, true);
  new Uint8Array(d.buffer, 44).fill(128);
  return URL.createObjectURL(new Blob([d.buffer], { type: "audio/wav" }));
}

class OwnPlayer {
  kind = $state<"" | "songs" | "radio">("");
  /** The album, or the station. */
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
  /** Focus plays it: at its end the list begins again. */
  round = false;
  #audio: HTMLAudioElement | undefined;
  #fails = 0;
  #late: ReturnType<typeof setTimeout> | undefined;
  #hushed = false;
  #still = "";

  constructor() {
    if (typeof localStorage === "undefined") return;
    try {
      const k = JSON.parse(localStorage.getItem(KEEP) ?? "{}");
      if (typeof k.volume === "number") this.volume = Math.min(100, Math.max(0, k.volume));
      this.shuffle = k.shuffle === true;
      if (["off", "all", "one"].includes(k.repeat)) this.repeat = k.repeat;
    } catch { /* as at first */ }
    // A film or a clip with sound begins: the music stops, and the keys of the keyboard belong to that.
    shared(() => document.addEventListener("play", (e) => { if (e.target instanceof HTMLVideoElement && !e.target.muted) { this.pause(); if (this.kind === "radio") this.#let(); this.#session(false); } }, true));
  }
  #keep() { try { localStorage.setItem(KEEP, JSON.stringify({ volume: this.volume, shuffle: this.shuffle, repeat: this.repeat })); } catch { /* full */ } }

  get song(): Song | undefined { return this.songs[this.order[this.at]]; }
  /** As the banner shows a player. None while nothing is chosen. */
  get told(): Told | undefined {
    if (!this.kind) return;
    const radio = this.kind === "radio", more = this.songs.length > 1;
    return {
      id: OWN, app: radio ? "Radio" : "Your songs", title: radio ? this.name : (this.song?.title ?? ""), artist: radio ? this.by : this.song?.artist || this.by, album: radio ? "" : this.name, cover: this.cover,
      playing: this.playing, pos: this.pos, len: this.len, at: 0, rate: 1, can: { play: true, pause: true, next: more, prev: !radio },
    };
  }

  // ---- What to play ----

  /** An album, from its first song or from the one that was pressed. `mixed`: shuffled, whatever the button says. */
  open(album: Album, from?: number, mixed = false) {
    if (!album.songs.length) return;
    if (mixed && !this.shuffle) { this.shuffle = true; this.#keep(); }
    this.#set("songs", album.id, album.name, album.by, album.cover);
    this.songs = album.songs;
    const first = from ?? (this.shuffle ? Math.floor(Math.random() * album.songs.length) : 0);
    this.order = orderOf(album.songs.length, this.shuffle, first);
    this.#fails = 0;
    this.#load(this.shuffle ? 0 : first);
  }
  tune(s: Station) {
    this.#set("radio", s.url, s.name, s.country, "");
    this.songs = []; this.order = [];
    this.#let(); // else it would go on with the song of before
    this.play();
  }
  #set(kind: "songs" | "radio", id: string, name: string, by: string, cover: string) {
    Object.assign(this, { kind, id, name, by, cover, problem: "", pos: 0, len: 0, round: false });
  }
  /** Is it this album or this station that is in the player? */
  has(kind: "songs" | "radio", id: string) { return this.kind === kind && this.id === id; }

  // ---- The buttons ----

  play() {
    if (!this.kind) return;
    const a = this.#sound();
    this.problem = "";
    this.playing = this.waiting = true;
    this.onstart();
    this.#session(true);
    if (this.kind === "radio") { // live: it goes on with what is sent now
      if (a.getAttribute("src") !== this.id) a.src = this.id;
      this.#wait();
    } else if (!a.getAttribute("src")) return this.#load(this.at);
    this.#go(a);
  }
  pause() {
    if (!this.playing) return;
    this.#quiet();
    if (this.kind === "radio") this.#rest(); else this.#audio?.pause();
  }
  toggle() { if (this.playing) this.pause(); else this.play(); }
  /** Silent at once, while Jarvis listens. Gives what lets it go on, which does nothing when it was paused or stopped meanwhile. */
  hush() {
    if (!this.playing) return () => {};
    this.#hushed = true;
    clearTimeout(this.#late);
    if (this.kind === "radio") this.#let(); else this.#audio?.pause();
    return () => { this.#hushed = false; if (this.playing) this.play(); };
  }
  next(pressed = true) {
    const to = nextOf(this.songs.length, this.at, this.repeat === "off" && this.round ? "all" : this.repeat, pressed);
    if (to >= 0) return this.#load(to);
    this.#quiet(); // the end of the list: it stands at the first song again
    this.at = 0;
    this.#let();
  }
  prev() {
    if (this.pos > 3 || this.songs.length < 2) return this.seek(0);
    this.#load(prevOf(this.songs.length, this.at, this.repeat));
  }
  seek(to: number) { if (this.#audio && this.kind === "songs") { this.#audio.currentTime = to; this.pos = to; } }
  setVolume(v: number) { this.volume = v; if (this.#audio) this.#audio.volume = v / 100; this.#keep(); }
  /** The song that plays goes on, the ones after it get another order. */
  setShuffle(on: boolean) {
    const now = this.order[this.at] ?? 0;
    this.shuffle = on;
    this.order = orderOf(this.songs.length, on, now);
    this.at = on ? 0 : now;
    this.#keep();
  }
  turnRepeat() { this.repeat = ({ off: "all", all: "one", one: "off" } as const)[this.repeat]; this.#keep(); }

  // ---- The sound ----

  #load(at: number) {
    const a = this.#sound(), song = this.songs[this.order[at]];
    if (!song) return;
    Object.assign(this, { at, pos: 0, len: 0, problem: this.#fails ? this.problem : "" });
    this.playing = this.waiting = true;
    this.onstart();
    a.src = url(song.path);
    this.#session(true);
    this.#go(a);
  }
  /** What is wrong with the sound comes as `error`. Here only: the window wants a press first. */
  #go(a: HTMLAudioElement) { a.play().catch((e) => { if (e?.name === "NotAllowedError") this.#quiet(); }); }
  #quiet() { this.playing = this.waiting = false; clearTimeout(this.#late); this.#state(); }
  /** Lets go of the file or the stream: nothing more is read. */
  #let() { const a = this.#audio; if (a?.getAttribute("src")) { a.removeAttribute("src"); a.load(); } this.pos = this.len = 0; }
  /** A station that rests is not read, and without a sound Windows takes the keys away: the play key would do nothing. So silence stands there. */
  #rest() {
    const a = this.#sound(), still = (this.#still ||= silence());
    a.src = still;
    a.play().then(() => { if (a.getAttribute("src") === still) a.pause(); }, () => { /* the next one plays already */ });
    this.pos = this.len = 0;
  }
  #wait() { clearTimeout(this.#late); this.#late = setTimeout(() => this.#failed(), SILENT); }
  #failed() {
    if (this.kind === "radio") {
      this.#quiet();
      this.#rest();
      this.problem = `${this.name} gives no sound now. Try it again later.`;
    } else if (++this.#fails >= Math.min(FAILS, this.songs.length)) {
      this.#quiet();
      this.#let();
      this.problem = this.songs.length > 1 ? "These songs cannot play. Is their folder still there?" : "This song cannot play. Is its folder still there?";
    } else {
      const last = nextOf(this.songs.length, this.at, this.repeat === "off" && this.round ? "all" : this.repeat, true) < 0;
      this.problem = `${this.song?.title} cannot play${last ? "" : ", so the next song came"}.`;
      this.next();
    }
  }
  #sound() {
    if (this.#audio) return this.#audio;
    const a = shared(() => new Audio());
    a.preload = "auto";
    a.volume = this.volume / 100;
    a.addEventListener("playing", () => { clearTimeout(this.#late); this.waiting = false; this.#fails = 0; });
    a.addEventListener("waiting", () => { if (!this.playing) return; this.waiting = true; if (this.kind === "radio") this.#wait(); });
    a.addEventListener("timeupdate", () => { if (a.getAttribute("src") && this.kind === "songs") { this.pos = a.currentTime; if (this.problem && a.currentTime > 6) this.problem = ""; } });
    a.addEventListener("durationchange", () => { this.len = this.kind === "songs" && Number.isFinite(a.duration) ? a.duration : 0; });
    a.addEventListener("ended", () => { if (this.kind === "radio") this.#failed(); else this.next(false); });
    a.addEventListener("pause", () => { if (this.playing && !this.#hushed && !a.ended && a.paused && a.getAttribute("src")) this.#quiet(); }); // Windows stopped it, such as headphones that left
    a.addEventListener("error", () => { if (a.getAttribute("src") && this.playing) this.#failed(); });
    return (this.#audio = a);
  }

  // ---- The keys of the keyboard ----

  #session(on: boolean) {
    const m = typeof navigator === "undefined" ? undefined : navigator.mediaSession;
    if (!m) return;
    const t = this.told, songs = this.kind === "songs";
    const cover = this.cover ? [{ src: url(this.cover) }] : [];
    m.metadata = on && t ? new MediaMetadata({ title: t.title + MARK, artist: t.artist, album: t.album, artwork: cover }) : null;
    const set = (what: MediaSessionAction, go: ((d: MediaSessionActionDetails) => void) | null) => { try { m.setActionHandler(what, on ? go : null); } catch { /* this window has no such key */ } };
    set("play", () => this.play());
    set("pause", () => this.pause());
    set("stop", () => this.pause());
    set("previoustrack", songs ? () => this.prev() : null);
    set("nexttrack", songs && this.songs.length > 1 ? () => this.next() : null);
    set("seekto", songs ? (d) => { if (d.seekTime !== undefined) this.seek(d.seekTime); } : null);
    m.playbackState = !on ? "none" : this.playing ? "playing" : "paused";
  }
  #state() { if (typeof navigator !== "undefined" && navigator.mediaSession?.metadata) navigator.mediaSession.playbackState = this.playing ? "playing" : "paused"; }
}
export const player = new OwnPlayer();
