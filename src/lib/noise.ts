// Rain and static for the clock of Focus, made here: no file and no download. `made` only counts, so `npm test` runs it.
import type { Level } from "./level";

export type Kind = "rain" | "static";
const LOUD = 0.09; // the same quiet level for both, as a share of the loudest there is

/** A piece of sound whose end runs into its start, so it can go round without a seam. Values from -1 to 1. */
export function made(kind: Kind, rate: number, secs: number, random: () => number = Math.random): Float32Array<ArrayBuffer> {
  const n = Math.floor(rate * secs), over = Math.floor(rate * 0.5), all = new Float32Array(n + over);
  const white = () => random() * 2 - 1, soft = 1 - Math.exp((-2 * Math.PI * (kind === "rain" ? 5200 : 7000)) / rate);
  let a = 0, b = 0, c = 0, low = 0;
  for (let i = 0; i < all.length; i++) {
    let x = white();
    if (kind === "rain") { // pink: less of it the higher it gets, as rain has it (Paul Kellet's three filters)
      a = 0.99765 * a + x * 0.099046; b = 0.963 * b + x * 0.2965164; c = 0.57 * c + x * 1.0526913;
      x = a + b + c + x * 0.1848;
    }
    all[i] = low += soft * (x - low);
  }
  if (kind === "rain") { // single drops: short, high and soft, some nearer than others
    for (let d = 0; d < secs * 26; d++) {
      const at = Math.floor(random() * all.length), len = Math.floor(rate * (0.004 + random() * 0.012)), hz = 1400 + random() * 3200, near = random() ** 3 * 2.2;
      for (let i = 0; i < len && at + i < all.length; i++) all[at + i] += near * Math.sin((2 * Math.PI * hz * i) / rate) * (1 - i / len) ** 3 * Math.min(1, i / 12);
    }
  }
  const out = all.slice(0, n);
  for (let i = 0; i < over; i++) { const p = i / over; out[i] = all[i] * Math.sqrt(p) + all[n + i] * Math.sqrt(1 - p); }
  let sum = 0, mid = 0;
  for (const v of out) mid += v;
  mid /= n;
  for (const v of out) sum += (v - mid) ** 2;
  const by = LOUD / Math.sqrt(sum / n);
  for (let i = 0; i < n; i++) out[i] = Math.max(-1, Math.min(1, (out[i] - mid) * by));
  return out;
}

/** A WAV file without a sound: 8 bits, 8,000 a second. Windows shows no keys for one under 5 seconds. */
export function silence(secs: number): Uint8Array<ArrayBuffer> {
  const n = 8000 * secs, b = new Uint8Array(44 + n).fill(128), v = new DataView(b.buffer), word = (at: number, w: string) => [...w].forEach((c, i) => (b[at + i] = c.charCodeAt(0)));
  word(0, "RIFF"); v.setUint32(4, 36 + n, true); word(8, "WAVEfmt "); v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, 1, true);
  v.setUint32(24, 8000, true); v.setUint32(28, 8000, true); v.setUint16(32, 1, true); v.setUint16(34, 8, true); word(36, "data"); v.setUint32(40, n, true);
  return b;
}

/** Plays it, with the few words of an audio element that the clock uses. It costs nothing while it is silent. */
export class Noise {
  paused = true;
  #kind: Kind;
  level: Level | undefined;
  /** Silence that goes along. The keys of the keyboard, and Windows, know only audio elements: they stop and start this one, and the clock follows it. */
  readonly el = new Audio();
  constructor(kind: Kind) { this.#kind = kind; this.el.loop = true; }
  async play() {
    this.paused = false;
    if (!this.el.getAttribute("src")) this.el.src = URL.createObjectURL(new Blob([silence(10)], { type: "audio/wav" }));
    await this.el.play();
    if (this.paused) return;
    if (!this.level) {
      const { Level: Made } = await import("./level"); // here, so that `npm test` needs no browser
      const had = this.level as Level | undefined;
      if (had) return had.ctx.resume(); // two presses while the sound card wakes up: one rain, not two over each other
      this.level = new Made(undefined, 0);
      const { ctx } = this.level, src = ctx.createBufferSource(), buf = ctx.createBuffer(2, ctx.sampleRate * 12, ctx.sampleRate);
      for (const side of [0, 1]) buf.copyToChannel(made(this.#kind, ctx.sampleRate, 12), side); // two of them: it stands around him
      Object.assign(src, { buffer: buf, loop: true });
      src.connect(this.level.in);
      src.start();
    }
    await this.level.ctx.resume();
  }
  pause() { this.paused = true; this.el.pause(); void this.level?.ctx.suspend(); }
  /** Over: the keys find nothing here any more. */
  let() { const src = this.el.getAttribute("src"); if (src) { this.el.removeAttribute("src"); this.el.load(); URL.revokeObjectURL(src); } }
}
