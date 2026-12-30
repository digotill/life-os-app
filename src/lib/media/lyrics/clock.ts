// The second of the song, smooth enough to move letters by. A player tells its place now and then, and not always the same as before: a small
// difference is made up for slowly, a large one is a jump in the song. No imports, so `npm test` runs it.
export class SongClock {
  #t = 0;
  #set = false;
  /** `told`: the place that the player says now. `dt`: seconds since the last picture. */
  next(told: number, dt: number, playing: boolean, rate = 1): number {
    const off = told - this.#t;
    if (!this.#set || !playing || Math.abs(off - dt * rate) > 0.4) this.#t = told;
    else this.#t += dt * rate + (off - dt * rate) * Math.min(1, dt * 2.5);
    this.#set = true;
    return this.#t;
  }
  again() { this.#set = false; }
}

/** Where the stage stops when the song is paused at `t`: with the whole line there and sharp, never with letters on their way. */
export function restAt(lines: { from: number; to: number; words: { at: number }[] }[], t: number): number {
  let i = lines.findLastIndex((l) => l.from - 0.1 <= t);
  if (i < 0) return t;
  const last = (n: number) => lines[n].words[lines[n].words.length - 1].at, leaves = (n: number) => lines[n].to - 0.36, near = (n: number) => lines[n]?.from - t <= 1.5;
  if (t > leaves(i) && !near(i + 1)) return Math.max(t, lines[i].to + 1.1); // an empty stage
  // One that leaves already, or before its last word has come to stand, gives way to the next.
  while ((t > leaves(i) || leaves(i) < last(i) + 0.3) && near(i + 1)) i++;
  return Math.max(t, Math.min(last(i) + 1.6, Math.max(leaves(i), Math.min(last(i) + 0.3, lines[i].to - 0.15))));
}

/** How far the stage is ahead of the song: a pause lets the line arrive, and after it the song catches up without a step back. */
export class Lead {
  #lead = 0;
  #was = 0;
  /** The second to draw. `rest`: from `restAt`. */
  next(t: number, dt: number, playing: boolean, rest: number): number {
    if (Math.abs(t - this.#was) > 0.4 + dt) this.#lead = 0; // another place in the song
    this.#was = t;
    this.#lead = playing ? Math.max(0, this.#lead - dt * 0.65) : Math.min(this.#lead + dt, Math.max(this.#lead, rest - t));
    return t + this.#lead;
  }
}
