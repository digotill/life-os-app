// Pure layout for a justified photo grid (rows of equal height that fill the width). No Svelte or Tauri imports, so `npm test` runs it.

export type Cell = { i: number; x: number; w: number };
export type Row = { h: number; cells: Cell[] };

/** A tile's width / height for a picture of ratio `r` (or `def` when not known yet). A 1:4 phone screenshot or a
    panorama gets a tile no thinner than 1:2 and no wider than 3.2:1, so one picture cannot take a whole row. */
export const tileRatio = (r: number | undefined, def: number) => Math.min(Math.max(r && r > 0 ? r : def, 0.5), 3.2);

/** One row of the pictures `from` to `to`: as high as fits the width with `full`, else `target`. */
function line(ratios: number[], from: number, to: number, width: number, target: number, gap: number, full: boolean): Row {
  let sum = 0;
  for (let k = from; k < to; k++) sum += ratios[k];
  const h = full ? (width - gap * (to - from - 1)) / sum : target;
  const cells: Cell[] = [];
  let acc = 0;
  for (let k = from; k < to; k++) { // cumulative rounding: the cells and gaps add up to the width with no drift
    const x = Math.round(acc + gap * (k - from));
    acc += ratios[k] * h;
    const end = Math.round(acc + gap * (k - from));
    cells.push({ i: k, x, w: Math.min(end - x, Math.round(width)) });
  }
  if (full) cells[cells.length - 1].w = Math.round(width) - cells[cells.length - 1].x; // absorb rounding
  return { h: Math.round(h), cells };
}

/** Ratios are width / height. Each row is scaled so its cells and gaps fill `width` exactly; the last row keeps `target` height unless `fill`. */
export function justify(ratios: number[], width: number, target: number, gap: number, fill = false): Row[] {
  const rows: Row[] = [];
  if (!(width > 0) || !(target > 0)) return rows;
  let from = 0;
  while (from < ratios.length) {
    let sum = 0, to = from, full = false;
    while (to < ratios.length && !full) { // add cells until the row at target height is full
      sum += ratios[to++];
      full = sum * target + gap * (to - from - 1) >= width;
    }
    rows.push(line(ratios, from, to, width, target, gap, full || fill));
    from = to;
  }
  return rows;
}

/** The same for rows with more of their group under them: the last one ends at the right edge too. A few pictures that are left over
    make a row somewhat higher, fewer than that go into the row above. */
export function closed(ratios: number[], width: number, target: number, gap: number): Row[] {
  const rows = justify(ratios, width, target, gap), last = rows.at(-1), end = last?.cells.at(-1);
  if (!last || !end || end.x + end.w >= Math.round(width)) return rows;
  const from = last.cells[0].i, to = end.i + 1, alone = line(ratios, from, to, width, target, gap, true);
  if (alone.h <= target * 1.6) return [...rows.slice(0, -1), alone];
  const above = rows.at(-2);
  return above ? [...rows.slice(0, -2), line(ratios, above.cells[0].i, to, width, target, gap, true)] : rows;
}

/** An even grid: every tile of the shape `even` has one size, `target` high at most as in the rows above, and together they fill the width. The last row starts at the left. */
export function grid(n: number, width: number, target: number, gap: number, even: number): Row[] {
  if (!(width > 0) || !(target > 0)) return [];
  const across = Math.max(1, Math.ceil((width + gap) / (target * even + gap))), w = (width - gap * (across - 1)) / across, h = Math.round(w / even);
  return Array.from({ length: Math.ceil(n / across) }, (_, r) => ({ h, cells: Array.from({ length: Math.min(across, n - r * across) }, (_, k) => ({ i: r * across + k, x: k * (w + gap), w })) }));
}
/** A picture of shape `r` may fill a tile of shape `even`: nearly the same, so little of it is cut. Another one is shown whole. */
export const fills = (r: number | undefined, even: number) => !r || Math.abs(Math.log(r / even)) < 0.16;

/** One strip of a wall: a row of tiles, or without `cells` the label above a group. `first` and `last` count over the whole wall,
    `cells[].i` in the group `k`. */
export type Block = { top: number; h: number; k: number; first: number; last: number; cells?: Cell[] };

/** The tiles of these rows as one drawing, for an SVG path: plain boxes with round corners, seen from `top`. */
export const outline = (rows: Pick<Block, "top" | "h" | "cells">[], top: number, r: number) => rows.map((b) => (b.cells ?? []).map((c) => {
  const w = c.w - 2 * r, h = b.h - 2 * r;
  return `M${c.x + r} ${b.top - top}h${w}a${r} ${r} 0 0 1 ${r} ${r}v${h}a${r} ${r} 0 0 1-${r} ${r}h${-w}a${r} ${r} 0 0 1-${r}-${r}v${-h}a${r} ${r} 0 0 1 ${r}-${r}z`;
}).join("")).join("");

/** Groups of pictures under each other, `after` px apart. The rows in `keep`, which follow each other, stay as they are, tile for
    tile: they are on the screen. What is above and below them is laid out with what is known now. `even`: a grid of that shape, which needs none of it. */
export function stack(groups: { n: number; head?: number }[], ratio: (k: number, i: number) => number, width: number, target: number, gap: number, after: number, keep: Block[] = [], even = 0) {
  const blocks: Block[] = [];
  let top = 0, gi = 0;
  if (!(width > 0)) return { blocks, total: 0 };
  groups.forEach((g, k) => {
    if (g.head) { blocks.push({ top, h: g.head, k, first: gi, last: gi - 1 }); top += g.head; }
    const put = (h: number, cells: Cell[]) => { blocks.push({ top, h, k, first: gi + cells[0].i, last: gi + cells[cells.length - 1].i, cells }); top += h + gap; };
    const rows = (from: number, to: number, how: typeof closed) => how(Array.from({ length: to - from }, (_, i) => ratio(k, from + i)), width, target, gap);
    const lay = (from: number, to: number, how: typeof closed) => { for (const r of rows(from, to, how)) put(r.h, from ? r.cells.map((c) => ({ ...c, i: c.i + from })) : r.cells); };
    const ends = (r?: { cells?: Cell[] }) => { const c = r?.cells?.at(-1); return !c || c.x + c.w >= Math.round(width); };
    const mine = even ? [] : keep.filter((b) => b.k === k && b.cells);
    // Not a row that would leave a hole: one picture came back above it (Undo), or it was the short last one and more came after it.
    while (mine.length && !ends(rows(0, mine[0].first - gi, closed).at(-1))) mine.shift();
    if (mine.length && mine[mine.length - 1].last - gi < g.n - 1 && !ends(mine[mine.length - 1])) mine.pop();
    if (mine.length) lay(0, mine[0].first - gi, closed);
    for (const b of mine) put(b.h, b.cells!);
    lay(mine.length ? mine[mine.length - 1].last + 1 - gi : 0, g.n, even ? (r, w, t, s) => grid(r.length, w, t, s, even) : justify);
    gi += g.n;
    top += after;
  });
  return { blocks, total: top };
}
