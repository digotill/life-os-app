// The focus timer lives here, not in the page, so it keeps running on other pages.
// It keeps the end time, not a count: a minimised window stops timers, and the time left is worked out again on return.
// The session ends when the window closes (agreed in the phase 3 grill), but its minutes stay: they are kept in
// localStorage while it runs, and go to focus.md the next time the window opens.
import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { logFocus } from "$lib/plan";
import { focused, hm, lengthOf, type Session } from "$lib/plan-logic";
import { Kept, slept } from "$lib/focus-kept";
import { sound } from "$lib/delight";
import { pet } from "$lib/delight";
import { say, unsay, pageSound } from "$lib/pill";
import { link } from "$lib/link/link.svelte";
import { Noise } from "$lib/noise";
import { Level } from "$lib/level";
import { DOWN, Swap, UP } from "$lib/soft";
import { keys } from "$lib/media/keys.svelte";
import { player } from "$lib/media/own.svelte";
import { shared } from "$lib/shell/keep.svelte";

const RUN = "focus.run"; // the running session: { start, end, seen }
const LONG = "focus.minutes"; // the length that was chosen last
const WAIT = "focus.wait"; // finished sessions that are not in focus.md yet
const kept = <T>(key: string): T | null => { try { return JSON.parse(localStorage.getItem(key) ?? "null"); } catch { return null; } };
const keep = (key: string, v: unknown) => { try { localStorage.setItem(key, JSON.stringify(v)); } catch {} };

class Focus {
  minutes = $state(25);
  end = $state(0); // when the running session ends, 0 when stopped
  start = 0;
  now = $state(Date.now());
  saved = $state(0); // bumps when a session is logged, so pages reload
  problem = $state("");
  last = $state(""); // what came of the session that just ended
  what = $state(""); // the task it runs for, "" for none
  #tick: ReturnType<typeof setInterval> | undefined;
  #pill = false; // the pill says the end, so it comes with the window minimised
  #seen = 0; // when the running session was last kept
  #kept: Kept;

  constructor() {
    const here = typeof localStorage !== "undefined";
    this.#kept = new Kept((here && kept<Session[]>(WAIT)) || [], (list) => keep(WAIT, list), logFocus);
    if (!here) return;
    this.minutes = lengthOf(String(kept(LONG) ?? "")) ?? 25;
    const run = kept<{ start: number; end: number; seen: number; what?: string }>(RUN);
    if (run) { this.what = run.what ?? ""; this.#log(focused(run.start, run.end, run.seen)); }
    else this.send();
    addEventListener("focus", () => this.send()); // a file that was held is free by then
  }

  get left() { return this.end ? Math.max(0, this.end - this.now) : this.minutes * 60_000; }
  get running() { return this.end > 0; }

  /** The length you choose. It stands there again after a restart. */
  long(minutes: number) { this.minutes = minutes; keep(LONG, minutes); }
  /** `until`: a clock that ran before goes on to its end, its minutes so far are in the log. */
  go(what = "", until = 0) {
    this.stop();
    this.last = "";
    this.what = what;
    this.start = this.now = Date.now();
    this.end = until || this.start + this.minutes * 60_000;
    this.#mark();
    this.#pill = false;
    say({ kind: "timer", topic: "focus", title: "Focus done", line: `${what ? `${what}, ` : ""}${this.minutes} minutes`, page: "/plan/focus", at: this.end }).then((took) => (this.#pill = took));
    if (music.auto) music.play(FADE_IN);
    clearInterval(this.#tick);
    this.#tick = setInterval(() => this.check(), 250);
  }
  /** Ends the session before its time. The minutes so far count. */
  stop(at = Date.now()) {
    if (!this.end) return;
    unsay("focus");
    const s = focused(this.start, this.end, at);
    this.#halt();
    this.last = s ? `${hm(s.minutes)} kept` : "Under a minute, not kept";
    this.#log(s);
  }
  #mark() {
    this.#seen = this.now;
    keep(RUN, { start: this.start, end: this.end, seen: this.now, what: this.what });
  }
  #halt() {
    if (this.end) music.end();
    this.end = 0;
    clearInterval(this.#tick);
  }
  check() {
    this.now = Date.now();
    if (this.end && slept(this.#seen, this.now)) this.stop(this.#seen);
    else if (this.end && this.now >= this.end) this.finish();
    else if (this.end && this.now - this.#seen >= 10_000) this.#mark();
  }
  finish() {
    const s = focused(this.start, this.end, this.end);
    this.#halt();
    if (pageSound(this.#pill)) sound("timer");
    pet("clap");
    this.last = `${hm(this.minutes)} done`;
    this.#log(s);
  }
  /** Writes a session to focus.md. One the file does not take waits, and goes when the window comes to the front or opens again. */
  #log(s: Session | null) {
    if (s) this.#kept.add({ ...s, what: this.what });
    try { localStorage.removeItem(RUN); } catch {}
    this.send();
  }
  async send() {
    if (!this.#kept.waiting) return;
    const why = await this.#kept.flush();
    this.problem = why && `Your minutes are kept here and not in the file yet. ${why}`;
    this.saved++;
  }
}

/** The beats a file can be saved for, in `<Life OS>\focus\beats`. No sound comes from the internet here. */
const BEATS = [
  { id: "wdDhTr_M7kA", name: "Flow state" },
  { id: "Dx5qFachd3A", name: "Jazz piano" },
  { id: "5yx6BWlEVcY", name: "Lo-fi" },
  { id: "S_MOd40zlYU", name: "Ambient" },
  { id: "aqKdwOkFu9Y", name: "Rain" },
  { id: "cI0zN1nG3PQ", name: "Thunderstorm" },
  { id: "4xDzrJKXOOY", name: "Synthwave" },
  { id: "Hlp6aawXVoY", name: "Classical" },
];

/** Made by the app itself, so they are always there (noise.ts). */
const MADE = [{ id: "rain", name: "Soft rain" }, { id: "static", name: "Static" }] as const;

const FADE_IN = 8000, FADE_OUT = 1800, TASTE = 8000; // ms; a sound that is picked while the clock stands is heard for a moment

/** The calm sound of the clock: a saved beat or one that is made here, that starts and stops with it. */
class Music {
  #choice = $state(""); // the beat that was picked once. An album or a station of an older version counts as none
  auto = $state(true); // it goes with the clock. Off is "No sound"
  #volume = 60;
  #saved = $state.raw<Record<string, string>>(); // beat -> its file
  #on = $state(false);
  problem = $state("");
  #audio: HTMLAudioElement | undefined; // for the saved ones
  #noise: Record<string, Noise> = {};
  #level: Level | undefined; // how loud #audio is
  #out: HTMLAudioElement | Noise | undefined; // the one that sounds, or sounded last
  #swap = new Swap(); // from one sound to another
  #ends: ReturnType<typeof setTimeout> | undefined; // the end of a fade out
  #left = { src: "", at: 0 }; // the file that was let go, and where it stood
  #hushed = false;
  #turn = 0; // a press takes the place of the one before, also while the list is still being read
  #taste: ReturnType<typeof setTimeout> | undefined;
  readonly beats = $derived([...BEATS.filter((b) => this.#saved?.[b.id]), ...MADE]);
  /** The one that was picked, else the first one that is saved. */
  readonly sound = $derived(this.beats.find((b) => b.id === this.#choice) ?? BEATS.find((b) => this.#saved?.[b.id]));

  constructor() {
    if (typeof window === "undefined") return;
    try {
      const s = JSON.parse(localStorage.getItem("lifeos.music") ?? "{}");
      if (typeof s.station === "string") this.#choice = s.station;
      if (s.volume > 0) this.#volume = Math.min(100, s.volume); // no slider is left to bring it back from 0
      if (typeof s.auto === "boolean") this.auto = s.auto;
    } catch {}
    this.#read();
    player.onstart = () => this.pause();
  }
  #reads: Promise<void> | undefined;
  #read() { return (this.#reads ??= invoke<Record<string, string>>("focus_beats").then((b) => { this.#saved = b; }, () => { this.#saved = {}; })); }

  get playing() { return this.#on; }
  /** Picks a beat, or "" for no sound, also while the clock runs. While it stands the beat is heard for a moment. */
  pick(id: string) {
    const other = !!id && (id !== this.sound?.id || this.#swap.leaving);
    this.auto = !!id;
    if (id) this.#choice = id;
    try { localStorage.setItem("lifeos.music", JSON.stringify({ station: this.#choice, volume: this.#volume, auto: this.auto })); } catch {}
    if (!id) return this.end();
    const start = (rise: number) => { this.play(rise); if (!focus.running) this.#taste = setTimeout(() => this.end(), TASTE); };
    // One sound goes down before the other comes: never both, and never a hard cut.
    if (other && this.#out && !this.#out.paused) {
      clearTimeout(this.#taste);
      this.#turn++;
      this.#on = true;
      return this.#swap.change(() => this.#to(0, DOWN), () => { this.#out?.pause(); start(UP); });
    }
    if (focus.running && !other && this.#on) return;
    start(focus.running ? FADE_IN : 700);
  }

  /** `rise`: how long it takes to come up. Short for a press, long with the clock. */
  async play(rise = UP) {
    clearTimeout(this.#taste);
    if (link.away) return;
    if (this.#swap.leaving) return; // the next one is on its way
    const turn = ++this.#turn;
    this.problem = "";
    await this.#read();
    if (turn !== this.#turn || !this.sound) return;
    player.pause();
    const id = this.sound.id, was = this.#out;
    if (MADE.some((m) => m.id === id)) this.#out = this.#noise[id] ??= this.#hears(shared(() => new Noise(id as "rain" | "static")), (n) => n.el);
    else {
      if (!this.#audio) {
        this.#audio = this.#hears(shared(() => new Audio()), (a) => a);
        this.#audio.loop = true;
        this.#level = new Level(this.#audio, 0);
        this.#audio.addEventListener("error", () => { if (this.#on && this.#out === this.#audio) { this.#on = false; this.problem = "This one cannot play. Pick another."; } });
      }
      const src = convertFileSrc(this.#saved![id], "stream");
      if (this.#audio.getAttribute("src") !== src) { this.#audio.src = src; if (this.#left.src === src) this.#audio.currentTime = this.#left.at; }
      this.#out = this.#audio;
    }
    if (was !== this.#out) was?.pause();
    this.#on = true;
    keys.take(this);
    this.#still();
    if (this.#out.paused) this.#to(0, 0);
    await this.#out.play().catch((e) => { if (e?.name === "NotAllowedError" && turn === this.#turn) this.#stands(); });
    if (turn === this.#turn && this.#on) this.#to(this.#volume / 100, rise); // with its first sound: from silence, or from where a fade out had come to
  }
  /** It stands while the clock goes on: the same key or button brings it back. Without a clock it is over. */
  pause() {
    if (!focus.running) return this.end();
    this.#turn++;
    if (!this.#on) return;
    this.#stands();
    this.#away(DOWN, () => this.#out?.pause());
  }
  /** It is over, with the clock or by "No sound". The file is let go, or the key of the keyboard would start it without a clock. */
  end() {
    clearTimeout(this.#taste);
    this.#turn++;
    const ms = this.#on ? FADE_OUT : this.#ends ? DOWN : 0;
    this.#stands();
    keys.drop(this);
    this.#away(ms, () => {
      this.#out?.pause();
      const a = this.#audio;
      if (a?.getAttribute("src")) { this.#left = { src: a.getAttribute("src")!, at: a.currentTime }; a.removeAttribute("src"); a.load(); }
      for (const n of Object.values(this.#noise)) n.let();
    });
  }
  #stands() { this.#on = false; this.#swap.cut(); keys.state(this); }
  #still() { clearTimeout(this.#ends); this.#ends = undefined; }
  #away(ms: number, then: () => void) { this.#still(); this.#to(0, ms); this.#ends = setTimeout(() => { this.#ends = undefined; then(); }, ms); }
  /** Windows, headphones or a film may stop it or let it go on without a word to us: what shows follows the sound itself. */
  #hears<T extends HTMLAudioElement | Noise>(one: T, of: (one: T) => HTMLAudioElement): T {
    const el = of(one);
    el.addEventListener("pause", () => {
      if (this.#out !== one || !el.paused || !this.#on || this.#hushed) return;
      this.#turn++;
      this.#stands();
      one.pause();
      this.#to(0, 0);
    });
    el.addEventListener("play", () => { if (this.#out === one && !el.paused && !this.#on && !this.#ends && focus.running) void this.play(); });
    return one;
  }
  /** "Life OS" at the end tells it from other players (`music/now.rs`). It has no mark of a song, as the cat would dance to it for the whole session. */
  about() { return { title: `${this.sound?.name} in Life OS`, artist: "Focus" }; }
  /** It is silent at once, without its fade, while Jarvis listens. Gives what lets it go on, if it was not stopped meanwhile. */
  hush() {
    const a = this.#out;
    if (!a || a.paused) return () => {};
    this.#hushed = true;
    a.pause();
    return () => { this.#hushed = false; if (this.#on) a.play().catch(() => {}); };
  }
  /** How loud the one that sounds is, 0 to 1. */
  #to(level: number, ms: number) { (this.#out === this.#audio ? this.#level : (this.#out as Noise | undefined)?.level)?.to(level, ms); }
}
export const music = new Music();

export const focus = new Focus();
if (typeof document !== "undefined") document.addEventListener("visibilitychange", () => focus.check());
