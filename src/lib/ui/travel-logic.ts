// How fast a page moves decides what it loads. The sums, with no Svelte and no page, so `npm test` runs them.

export type Pace = "still" | "slow" | "middle" | "fast";
/** This long without a move, in ms: the page stands. A hand that holds the bar still counts too. */
export const REST = 80;
/** In screens a second. Up to the first one pictures are asked for, up to the second the tiles are still built. */
const SLOW = 2.5, MIDDLE = 6;

/** One box that scrolls. Tell it every move. */
export class Way {
  #x = 0; #y = 0; #t = -Infinity; #speed = 0;
  /** 1 down or to the right, -1 back, 0 while it never moved. */
  way = 0;
  constructor(x = 0, y = 0) { this.#x = x; this.#y = y; }
  moved(x: number, y: number, t: number, wide: number, high: number) {
    const down = y - this.#y, side = x - this.#x, part = Math.max(Math.abs(down) / (high || 1), Math.abs(side) / (wide || 1));
    if (!part) return;
    const gap = t - this.#t, now = part / (Math.min(50, Math.max(4, gap)) / 1000); // a jump out of rest has no time of its own: it is fast
    this.#speed = gap > REST ? now : (this.#speed + now) / 2;
    this.way = Math.sign(down || side);
    this.#x = x; this.#y = y; this.#t = t;
  }
  pace(t: number): Pace { return t - this.#t >= REST ? "still" : this.#speed > MIDDLE ? "fast" : this.#speed > SLOW ? "middle" : "slow"; }
}

export type Span = { top: number; bottom: number };
/** The order in which things near the screen get their turn, as places in the list: what is on the screen, its middle first, then what
    comes next on the way. What lies behind is left out, it may never be seen again. */
export function turns(list: Span[], from: number, to: number, way: number): number[] {
  const mid = (from + to) / 2, far = (s: Span) => Math.abs((s.top + s.bottom) / 2 - mid), on = (s: Span) => s.bottom > from && s.top < to;
  return list.map((_, i) => i).filter((i) => on(list[i]) || !way || (way > 0 ? list[i].top >= to : list[i].bottom <= from))
    .sort((a, b) => +on(list[b]) - +on(list[a]) || far(list[a]) - far(list[b]));
}

/** The rows of a wall that a scroll brought near the screen and that are not built yet: they stand as plain boxes, and a few in each
    frame become real, unless the page flies. Rows that come any other way are built at once. */
export class Late {
  #near = new Set<string>();
  plain: ReadonlySet<string> = new Set<string>();
  /** The rows near the screen now. True while some of them have their turn in the next frame. */
  look(rows: (Span & { key: string })[], from: number, to: number, way: number, pace: Pace, few: number) {
    const late = rows.filter((r) => this.plain.has(r.key) || !this.#near.has(r.key));
    // At rest what lies behind gets its turn too, last: a press on a key or a tab may go there.
    const next = pace === "fast" ? [] : [...new Set([...turns(late, from, to, way), ...(pace === "still" ? late.keys() : [])])].slice(0, few).map((i) => late[i].key);
    this.#near = new Set(rows.map((r) => r.key));
    this.plain = new Set(late.map((r) => r.key).filter((k) => !next.includes(k)));
    return next.length > 0 && this.plain.size > 0;
  }
  /** Everything near is built now. */
  all(keys: string[]) { this.#near = new Set(keys); if (this.plain.size) this.plain = new Set(); }
}
