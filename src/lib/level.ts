// How loud a sound is, moved without a crackle. The `volume` of an audio element moves in steps, and each step is a small jump in the wave:
// over a deep, calm sound that is a crackle for as long as it moves, the louder the more. Here the browser moves the level itself, sample by sample. It is only the sound of this app, never Windows.
import { fadeLevel } from "./fade";

const PARTS = 24; // straight pieces a curve is made of

export class Level {
  readonly ctx: AudioContext;
  readonly in: GainNode;
  /** `ahead`: how much sound is held ready, so a busy laptop tears fewer holes in it. In seconds, or "playback" where the words of a song must keep in step. */
  constructor(from: HTMLMediaElement | undefined, level: number, ahead: number | "playback" = 0.1) {
    this.ctx = new AudioContext({ latencyHint: ahead });
    this.in = this.ctx.createGain();
    this.in.gain.value = level;
    this.in.connect(this.ctx.destination);
    if (!from) return;
    from.crossOrigin = "anonymous"; // the file server of the app allows it. Without this it would be silent
    this.ctx.createMediaElementSource(from).connect(this.in);
    from.addEventListener("play", () => void this.ctx.resume());
    for (const end of ["pause", "emptied"]) from.addEventListener(end, () => { if (from.paused) void this.ctx.suspend(); }); // it costs nothing while it is silent
  }
  /** From where it is now to `level`, 0 to 1, in `ms`. Called again it goes on from there. */
  to(level: number, ms: number) {
    const g = this.in.gain, from = g.value, now = this.ctx.currentTime;
    g.cancelAndHoldAtTime(now);
    if (ms <= 0) return void g.setValueAtTime(level, now);
    for (let i = 1; i <= PARTS; i++) g.linearRampToValueAtTime(fadeLevel(from, level, i / PARTS, level < from), now + (ms / 1000) * (i / PARTS));
  }
}
