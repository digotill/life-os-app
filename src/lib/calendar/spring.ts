// A spring that comes to rest without a swing, worked out once and handed to the browser as key frames.
// It can be sent somewhere else on its way: it goes on from where it is, with the speed it has.

/** Where the spring is `sec` after it left `x0` from its goal with speed `v0`: [distance to the goal, speed]. */
export function spring(k: number, x0: number, v0: number) {
  const w = Math.sqrt(k), b = v0 + w * x0;
  return (sec: number): [number, number] => {
    const e = Math.exp(-w * sec);
    return [e * (x0 + b * sec), e * (b - w * (x0 + b * sec))];
  };
}

/** One number on its way. Times are in ms, from any clock that only goes on. */
export class Moving {
  to: number;
  #k: number;
  #path: (sec: number) => [number, number] = () => [0, 0];
  #since = 0;
  constructor(at: number, k: number) { this.to = at; this.#k = k; }

  /** Where it is, and its speed for each second. */
  at(now: number): [number, number] {
    const [d, v] = this.#path(Math.max(0, now - this.#since) / 1000);
    return [this.to + d, v];
  }
  go(to: number, now: number) {
    const [x, v] = this.at(now);
    this.to = to;
    this.#since = now;
    this.#path = spring(this.#k, x - to, v);
  }
  /** There at once. */
  jump(to: number) { this.to = to; this.#path = () => [0, 0]; }
  /** How long until it is less than `eps` from its goal, for good. */
  left(now: number, eps: number): number {
    for (let t = 2400; t > 0; t -= 1000 / 60) if (Math.abs(this.at(now + t)[0] - this.to) >= eps) return t + 1000 / 60;
    return Math.abs(this.at(now)[0] - this.to) >= eps ? 1000 / 60 : 0;
  }
}

/** The moments to draw between now and `ms`: many while it is fast, few while it comes to rest. */
export function moments(ms: number): number[] {
  const out: number[] = [];
  for (let t = 0; t < ms; t += t < 130 ? 1000 / 60 : t < 300 ? 25 : 50) out.push(t);
  return [...out, ms];
}
