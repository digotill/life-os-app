// The focus timer lives here, not in the page, so it keeps running on other pages.
// It keeps the end time, not a count: a minimised window stops timers, and the time left is worked out again on return.
// The session ends when the window closes (agreed in the phase 3 grill), but its minutes stay: they are kept in
// localStorage while it runs, and go to focus.md the next time the window opens.
import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { logFocus } from "$lib/plan";
import { focused, hm, type Session } from "$lib/plan-logic";
import { Kept, slept } from "$lib/focus-kept";
import { fadeLevel } from "$lib/fade";
import { sound } from "$lib/delight";
import { say, unsay, pageSound } from "$lib/pill";
import { link } from "$lib/link/link.svelte";
import { soundOf } from "$lib/focus-sound";
import { mine } from "$lib/media/mine.svelte";
import { now } from "$lib/media/now.svelte";
import { player } from "$lib/media/own.svelte";
import { onPhone } from "$lib/phone";
import { shared } from "$lib/shell/keep.svelte";

const RUN = "focus.run"; // the running session: { start, end, seen }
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
  gain = 0; // the minutes it gave
  what = $state(""); // the task it runs for, "" for none
  #tick: ReturnType<typeof setInterval> | undefined;
  #pill = false; // the pill says the end, so it comes with the window minimised
  #seen = 0; // when the running session was last kept
  #kept: Kept;

  constructor() {
    const here = typeof localStorage !== "undefined";
    this.#kept = new Kept((here && kept<Session[]>(WAIT)) || [], (list) => keep(WAIT, list), logFocus);
    if (!here) return;
    const run = kept<{ start: number; end: number; seen: number; what?: string }>(RUN);
    if (run) { this.what = run.what ?? ""; this.#log(focused(run.start, run.end, run.seen)); }
    else this.send();
    addEventListener("focus", () => this.send()); // a file that was held is free by then
  }

  get left() { return this.end ? Math.max(0, this.end - this.now) : this.minutes * 60_000; }
  get running() { return this.end > 0; }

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
    if (music.auto) music.play();
    clearInterval(this.#tick);
    this.#tick = setInterval(() => this.check(), 250);
  }
  /** Ends the session before its time. The minutes so far count. */
  stop(at = Date.now()) {
    if (!this.end) return;
    unsay("focus");
    const s = focused(this.start, this.end, at);
    this.#halt();
    this.gain = s?.minutes ?? 0;
    this.last = s ? `${hm(s.minutes)} kept` : "under a minute, not kept";
    this.#log(s);
  }
  #mark() {
    this.#seen = this.now;
    keep(RUN, { start: this.start, end: this.end, seen: this.now, what: this.what });
  }
  #halt() {
    if (this.end && music.auto) music.pause();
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
    this.gain = s?.minutes ?? 0;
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

/** The beats a file can be saved for, in `<Life OS>\focus\beats`. Only a saved one is offered: no sound comes from the internet here, but for a station. */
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

const FADE_IN = 8000, FADE_OUT = 1800; // ms
const STEP = 40; // ms between volume steps: small steps, so a fade has no audible stairs

/** The calm sound of the clock: a saved beat plays here, your songs and a station play in the player of Media > Music, and for "what I already
    play" it presses the buttons of the player that is open. */
class Music {
  choice = $state(""); // see focus-sound.ts
  auto = $state(true); // play and pause with the timer
  #volume = $state(60); // of the beats
  #saved = $state.raw<Record<string, string>>(); // beat -> its file
  #on = $state(false); // a beat sounds, or a foreign player was started here
  #held = $state(""); // that player
  #said = $state(""); // what went wrong here
  #audio: HTMLAudioElement | undefined;
  #lvl = 0; // the volume the beat has now, 0 to 100
  #ramp: ReturnType<typeof setInterval> | undefined;
  #turn = 0; // a press takes the place of the one before, also while a list is still being read
  readonly beats = $derived(BEATS.filter((b) => this.#saved?.[b.id]));
  readonly sound = $derived(soundOf(this.choice, {
    beats: this.#saved && this.beats.map((b) => b.id), songs: mine.shelf?.albums.map((a) => a.id),
    stations: onPhone() ? [] : mine.lists?.stations.map((s) => s.url), now: !onPhone(), // a phone has no player of the PC, and no radio
  }));

  constructor() {
    if (typeof window === "undefined") return;
    try {
      const s = JSON.parse(localStorage.getItem("lifeos.music") ?? "{}");
      if (typeof s.station === "string") this.choice = s.station;
      if (typeof s.volume === "number") this.#volume = Math.min(100, Math.max(0, s.volume));
      if (typeof s.auto === "boolean") this.auto = s.auto;
    } catch {}
    this.#read();
    player.onstart = () => { if (this.sound?.kind === "beat") this.pause(); };
  }
  #reads: Promise<void> | undefined;
  #read() { return (this.#reads ??= invoke<Record<string, string>>("focus_beats").then((b) => { this.#saved = b; }, () => { this.#saved = {}; })); }
  save() { try { localStorage.setItem("lifeos.music", JSON.stringify({ station: this.choice, volume: this.#volume, auto: this.auto })); } catch {} }

  get playing() {
    const s = this.sound;
    if (s?.kind === "songs" || s?.kind === "radio") return player.playing && player.has(s.kind, s.id);
    return this.#on && !(this.#held && now.hears && now.list.some((p) => p.id === this.#held && !p.playing)); // paused over there
  }
  get problem() {
    const s = this.sound;
    return this.#said || (s && (s.kind === "songs" || s.kind === "radio") && player.has(s.kind, s.id) ? player.problem : "");
  }
  /** Its name, for the card. */
  get name() {
    const s = this.sound;
    return !s ? "" : s.kind === "beat" ? (BEATS.find((b) => b.id === s.id)?.name ?? "") : s.kind === "songs" ? (s.id ? (mine.shelf?.albums.find((a) => a.id === s.id)?.name ?? "Your songs") : "All your songs")
      : s.kind === "radio" ? (mine.lists?.stations.find((x) => x.url === s.id)?.name ?? "Radio") : (now.there?.app ?? "Another player");
  }
  /** Your songs and the radio have the volume of their player, a beat has its own. */
  get volume() { return this.sound?.kind === "beat" || !this.sound ? this.#volume : player.volume; }
  setVolume(v: number) {
    if (this.sound?.kind !== "beat") return player.setVolume(v);
    this.#volume = v;
    this.save();
    if (this.#audio && !this.#ramp && this.#on) this.#level(v);
  }

  async play() {
    if (link.away) return;
    const turn = ++this.#turn;
    this.#said = "";
    await this.#read();
    if (this.choice.startsWith("songs:")) await (mine.shelf ?? mine.loadSongs());
    if (this.choice.startsWith("radio:")) await (mine.lists ?? mine.loadLists());
    const s = this.sound;
    if (turn !== this.#turn || !s) return;
    if (s.kind === "beat") return this.#beat(s.id);
    if (s.kind === "now") {
      this.#on = true;
      this.#held = "";
      try {
        const id = await now.goOn();
        if (turn === this.#turn) this.#held = id;
        else if (!this.#on) now.press(id, "pause").catch(() => {}); // stopped before the player had answered
      } catch (e) { if (turn === this.#turn) { this.#on = false; this.#said = String(e); } }
      return;
    }
    if (player.has(s.kind, s.id)) { if (!player.playing) player.play(); }
    else if (s.kind === "radio") player.tune(mine.lists!.stations.find((x) => x.url === s.id)!);
    else player.open(s.id ? mine.shelf!.albums.find((a) => a.id === s.id)! : mine.every);
    player.round = true; // a session can be longer than an album
  }
  pause() {
    this.#turn++;
    const s = this.sound;
    if (s?.kind === "songs" || s?.kind === "radio") { if (player.has(s.kind, s.id)) { player.pause(); player.round = false; } return; }
    if (!this.#on) return;
    this.#on = false;
    if (s?.kind === "now") { if (this.#held) now.press(this.#held, "pause").catch((e) => (this.#said = String(e))); this.#held = ""; }
    else this.#fade(true);
  }
  /** A beat is silent at once, without its fade, while Jarvis listens. Gives what lets it go on, if it was not stopped meanwhile. */
  hush() {
    const a = this.#audio;
    if (!a || a.paused) return () => {};
    a.pause();
    return () => { if (this.#on && this.sound?.kind === "beat") a.play().catch(() => {}); };
  }
  pick(choice: string) {
    if (choice === this.choice && this.sound) return;
    const on = this.playing;
    if (on) this.pause();
    if (on || this.#ramp) { this.#stopRamp(); this.#audio?.pause(); this.#level(0); } // the next one does not sound over the fade of this one
    this.choice = choice;
    this.#said = "";
    this.save();
    if (on) this.play();
  }

  // ---- A beat ----

  #beat(id: string) {
    player.pause();
    const src = convertFileSrc(this.#saved![id], "stream");
    if (!this.#audio) {
      this.#audio = shared(() => new Audio());
      this.#audio.loop = true;
      this.#audio.addEventListener("error", () => { if (this.#on && this.sound?.kind === "beat") { this.#stopRamp(); this.#on = false; this.#said = "This one cannot play. Pick another."; } });
    }
    if (this.#audio.getAttribute("src") !== src) { this.#audio.src = src; this.#lvl = 0; }
    this.#on = true;
    this.#level(this.#lvl);
    this.#audio.play().catch(() => {});
    this.#fade(false); // from silence, or from where a fade out had come to
  }
  #level(v: number) { this.#lvl = v; if (this.#audio) this.#audio.volume = Math.min(1, Math.max(0, Math.round(v) / 100)); }
  /** Moves the volume to the slider (up) or to 0 (down, then pauses). The slider is read live, so moving it mid-fade works. */
  #fade(down: boolean) {
    this.#stopRamp();
    const t0 = Date.now(), from = this.#lvl;
    this.#ramp = setInterval(() => {
      const p = Math.min(1, (Date.now() - t0) / (down ? FADE_OUT : FADE_IN));
      this.#level(fadeLevel(from, down ? 0 : this.#volume, p, down));
      if (p < 1) return;
      this.#stopRamp();
      if (down) this.#audio?.pause();
    }, STEP);
  }
  #stopRamp() { clearInterval(this.#ramp); this.#ramp = undefined; }
}
export const music = new Music();

export const focus = new Focus();
if (typeof document !== "undefined") document.addEventListener("visibilitychange", () => focus.check());
