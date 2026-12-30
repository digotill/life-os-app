// How the map of the notes finds its shape: notes push each other away, a link pulls two together, and the notes of one folder keep near each
// other, and more loosely the folders of one place. Pure numbers, so graph.worker.ts runs it beside the page and tests/graph.test.mjs without one. Thousands of notes: far ones push as
// one (Barnes and Hut).

const PUSH = 90, LINK = 34, TOGETHER = 0.09, PLACE = 0.05, MIDDLE = 0.02, SLOW = 0.62, COOL = 0.0228, FAR = 0.9;
export const STILL = 0.003;

/** The places of `n` notes. `at` holds x, y, x, y: from last time where one is known, NaN where not. */
export class Graph {
  readonly n: number;
  at: Float32Array;
  heat = 1;
  #v: Float32Array;
  #links: Uint32Array;
  #pull: Float32Array; // for each link: how strong, and how much of it moves its first note
  #group: Uint16Array;
  #groups: number;
  #place: Uint16Array; // of each group
  held = -1;
  #kids = new Int32Array(0); #mass = new Float32Array(0); #cx = new Float32Array(0); #cy = new Float32Array(0); #next: Int32Array;

  constructor(n: number, links: Uint32Array, group: Uint16Array, at?: Float32Array, /** the place that each group is in */ place: Uint16Array = new Uint16Array(0)) {
    this.n = n; this.#links = links; this.#group = group; this.#v = new Float32Array(2 * n); this.#next = new Int32Array(n);
    this.#groups = group.reduce((m, g) => Math.max(m, g + 1), 0);
    this.#place = place.length ? place : new Uint16Array(this.#groups);
    const deg = new Uint32Array(n);
    for (const i of links) deg[i]++;
    this.#pull = new Float32Array(links.length);
    for (let l = 0; l < links.length; l += 2) { const a = deg[links[l]], b = deg[links[l + 1]]; this.#pull[l] = 1 / Math.min(a, b); this.#pull[l + 1] = b / (a + b); }
    this.at = at?.length === 2 * n ? at.slice() : new Float32Array(2 * n).fill(NaN);
    this.#seed();
  }
  /** New notes begin near their folder, and the folders on a spiral: the same notes give the same map every time. */
  #seed() {
    const many = new Uint32Array(this.#groups), sum = new Float64Array(3 * this.#groups);
    for (let i = 0; i < this.n; i++) { const g = this.#group[i]; many[g]++; if (!Number.isNaN(this.at[2 * i])) { sum[3 * g] += this.at[2 * i]; sum[3 * g + 1] += this.at[2 * i + 1]; sum[3 * g + 2]++; } }
    const put = new Uint32Array(this.#groups), wide = 14 * Math.sqrt(this.n);
    for (let i = 0; i < this.n; i++) {
      if (!Number.isNaN(this.at[2 * i])) continue;
      const g = this.#group[i], k = sum[3 * g + 2], turn = g * 2.399963, out = wide * Math.sqrt((g + 0.5) / this.#groups);
      const x = k ? sum[3 * g] / k : Math.cos(turn) * out, y = k ? sum[3 * g + 1] / k : Math.sin(turn) * out, j = put[g]++, r = 9 * Math.sqrt(j + 0.5), a = j * 2.399963;
      this.at[2 * i] = x + Math.cos(a) * r; this.at[2 * i + 1] = y + Math.sin(a) * r;
    }
  }
  get still() { return this.heat < STILL && this.held < 0; }

  tick() {
    const { n, at } = this, v = this.#v;
    this.heat += ((this.held >= 0 ? 0.3 : 0) - this.heat) * COOL;
    if (!n) return;
    const L = this.#links, P = this.#pull;
    for (let l = 0; l < L.length; l += 2) {
      const a = 2 * L[l], b = 2 * L[l + 1], dx = at[b] + v[b] - at[a] - v[a] || 1e-3, dy = at[b + 1] + v[b + 1] - at[a + 1] - v[a + 1] || 1e-3, d = Math.hypot(dx, dy), f = ((d - LINK) / d) * this.heat * P[l], w = P[l + 1];
      v[b] -= dx * f * w; v[b + 1] -= dy * f * w; v[a] += dx * f * (1 - w); v[a + 1] += dy * f * (1 - w);
    }
    const mid = new Float64Array(3 * this.#groups);
    for (let i = 0; i < n; i++) { const g = 3 * this.#group[i]; mid[g] += at[2 * i]; mid[g + 1] += at[2 * i + 1]; mid[g + 2]++; }
    const all = new Float64Array(3 * this.#groups), two = this.#place.some((p) => p);
    for (let g = 0; g < this.#groups; g++) for (let k = 0; k < 3; k++) all[3 * this.#place[g] + k] += mid[3 * g + k];
    this.#tree();
    for (let i = 0; i < n; i++) {
      const g = 3 * this.#group[i], x = at[2 * i], y = at[2 * i + 1];
      v[2 * i] += ((mid[g] / mid[g + 2] - x) * TOGETHER - x * MIDDLE) * this.heat;
      v[2 * i + 1] += ((mid[g + 1] / mid[g + 2] - y) * TOGETHER - y * MIDDLE) * this.heat;
      if (two) { const p = 3 * this.#place[this.#group[i]]; v[2 * i] += (all[p] / all[p + 2] - x) * PLACE * this.heat; v[2 * i + 1] += (all[p + 1] / all[p + 2] - y) * PLACE * this.heat; }
      this.#push(i);
    }
    for (let i = 0; i < n; i++) {
      if (i === this.held) { v[2 * i] = v[2 * i + 1] = 0; continue; }
      v[2 * i] *= SLOW; v[2 * i + 1] *= SLOW;
      at[2 * i] += v[2 * i]; at[2 * i + 1] += v[2 * i + 1];
    }
  }

  // ---- The square cut in four, and in four again, until each holds one note. A cell's child is a cell (> 0), a note (-1 - i) or nothing (0). ----
  #size = 0; #used = 0;
  #tree() {
    const { n, at } = this;
    if (this.#mass.length < 2 * n + 64) { const c = 4 * n + 64; this.#kids = new Int32Array(4 * c); this.#mass = new Float32Array(c); this.#cx = new Float32Array(c); this.#cy = new Float32Array(c); }
    let l = Infinity, t = Infinity, r = -Infinity, b = -Infinity;
    for (let i = 0; i < n; i++) { const x = at[2 * i], y = at[2 * i + 1]; if (x < l) l = x; if (x > r) r = x; if (y < t) t = y; if (y > b) b = y; }
    const size = (this.#size = Math.max(r - l, b - t, 1)), K = this.#kids, M = this.#mass, X = this.#cx, Y = this.#cy, top = M.length - 1;
    const fresh = () => { const c = ++this.#used; K.fill(0, 4 * c, 4 * c + 4); M[c] = X[c] = Y[c] = 0; return c; };
    this.#used = 0; this.#next.fill(-1);
    fresh();
    for (let i = 0; i < n; i++) {
      const x = at[2 * i], y = at[2 * i + 1];
      let c = 1, cl = l, ct = t, s = size;
      for (let deep = 0; ; deep++) {
        M[c]++; X[c] += x; Y[c] += y;
        s /= 2;
        const q = (x >= cl + s ? 1 : 0) + (y >= ct + s ? 2 : 0), at4 = 4 * c + q, kid = K[at4];
        if (q & 1) cl += s;
        if (q & 2) ct += s;
        if (!kid) { K[at4] = -1 - i; break; }
        if (kid > 0) { c = kid; continue; }
        const j = -1 - kid;
        if (deep > 24 || this.#used >= top) { this.#next[i] = j; K[at4] = -1 - i; break; } // they lie on each other
        const cell = fresh();
        K[at4] = cell;
        // The note that was here goes one deeper, with all that lie on it.
        const h = s / 2, p = (at[2 * j] >= cl + h ? 1 : 0) + (at[2 * j + 1] >= ct + h ? 2 : 0);
        K[4 * cell + p] = kid;
        for (let m = j; m >= 0; m = this.#next[m]) { M[cell]++; X[cell] += at[2 * m]; Y[cell] += at[2 * m + 1]; }
        c = cell;
      }
    }
    for (let c = 1; c <= this.#used; c++) { X[c] /= M[c]; Y[c] /= M[c]; }
  }
  #stack = new Int32Array(512); #sizes = new Float32Array(512);
  #push(i: number) {
    const { at } = this, x = at[2 * i], y = at[2 * i + 1], K = this.#kids, S = this.#stack, Z = this.#sizes;
    let vx = 0, vy = 0, top = 1;
    S[0] = 1; Z[0] = this.#size;
    const from = (px: number, py: number, m: number) => {
      let dx = px - x, dy = py - y, d = dx * dx + dy * dy;
      if (d === 0) { dx = ((i * 7919) % 13) / 13 - 0.46; dy = ((i * 104729) % 17) / 17 - 0.47; d = dx * dx + dy * dy; } // on each other: apart, each its own way
      const f = (-PUSH * m) / Math.max(d, 30);
      vx += dx * f; vy += dy * f;
    };
    while (top) {
      const c = S[--top], s = Z[top], dx = this.#cx[c] - x, dy = this.#cy[c] - y;
      if (s * s < FAR * FAR * (dx * dx + dy * dy)) { from(this.#cx[c], this.#cy[c], this.#mass[c]); continue; }
      for (let q = 0; q < 4; q++) {
        const kid = K[4 * c + q];
        if (kid > 0) { S[top] = kid; Z[top++] = s / 2; }
        else if (kid < 0) for (let j = -1 - kid; j >= 0; j = this.#next[j]) if (j !== i) from(at[2 * j], at[2 * j + 1], 1);
      }
    }
    this.#v[2 * i] += vx * this.heat; this.#v[2 * i + 1] += vy * this.heat;
  }
}
