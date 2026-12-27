// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { closed, fills, grid, justify, outline, stack, tileRatio } from "../src/lib/media/justify.ts";

test("full rows fill the width and share one height", () => {
  const r = [1.5, 0.75, 1.78, 1, 1, 1.33, 0.66, 2, 1.5, 1, 1.2, 0.8];
  const rows = justify(r, 1000, 200, 4);
  for (const row of rows.slice(0, -1)) {
    const last = row.cells.at(-1);
    assert.equal(last.x + last.w, 1000);
    row.cells.forEach((c, k) => k && assert.equal(c.x - (row.cells[k - 1].x + row.cells[k - 1].w), 4));
    assert.ok(row.h <= 200 + 1);
  }
  assert.equal(rows.flatMap((x) => x.cells).length, r.length);
});

test("the last row is not stretched", () => {
  const rows = justify([1, 1, 1], 1000, 200, 4);
  assert.equal(rows.length, 1);
  assert.equal(rows[0].h, 200);
  assert.equal(rows[0].cells.at(-1).x + rows[0].cells.at(-1).w, 608);
  const f = justify([1, 1, 1], 1000, 200, 4, true)[0];
  assert.equal(f.cells.at(-1).x + f.cells.at(-1).w, 1000);
});

test("a very wide image never exceeds the width; empty and bad input are safe", () => {
  const rows = justify([10], 500, 200, 4);
  assert.ok(rows[0].cells[0].w <= 500);
  assert.deepEqual(justify([], 500, 200, 4), []);
  assert.deepEqual(justify([1], 0, 200, 4), []);
});

test("a tile keeps the picture's own ratio and clamps only extremes", () => {
  assert.equal(tileRatio(0.5625, 4 / 3), 0.5625); // a 9:16 phone photo stays 9:16
  assert.equal(tileRatio(0.25, 4 / 3), 0.5); // a 1:4 screenshot gets a 1:2 tile; the tile letterboxes it
  assert.equal(tileRatio(8, 4 / 3), 3.2);
  assert.equal(tileRatio(undefined, 4 / 3), 4 / 3);
  assert.equal(tileRatio(0, 16 / 9), 16 / 9);
});

test("the last row of a closed block ends at the right edge, and no row gets very high", () => {
  const shapes = [1.33, 0.75, 1.78, 0.56, 1, 1.5];
  for (let n = 1; n < 40; n++) {
    const r = Array.from({ length: n }, (_, i) => shapes[(i * 7) % 6]), rows = closed(r, 1000, 200, 4), last = rows.at(-1).cells.at(-1);
    assert.deepEqual(rows.flatMap((x) => x.cells.map((c) => c.i)), r.map((_, i) => i));
    if (rows.length > 1) assert.equal(last.x + last.w, 1000, `${n} pictures`);
    for (const x of rows) assert.ok(x.h <= 320 && x.h >= 100, `${n} pictures: a row of ${x.h}`);
  }
});

test("5,000 photos of unknown shape: a long pull, then small steps, and nothing on the screen moves", () => {
  const shapes = [4 / 3, 3 / 4, 16 / 9, 9 / 16, 1, 3 / 2], real = (n) => shapes[(n * 7) % 6], known = new Set(), SCREEN = 800, NEAR = 900;
  const groups = Array.from({ length: 20 }, () => ({ n: 250, head: 52 }));
  const lay = (keep = []) => stack(groups, (k, i) => (known.has(k * 250 + i) ? real(k * 250 + i) : 4 / 3), 1200, 200, 8, 14, keep);
  const seen = (w, y, more = 0) => w.blocks.filter((b) => b.cells && b.top + b.h > y - more && b.top < y + SCREEN + more);
  const at = (w, y) => seen(w, y).flatMap((b) => b.cells.map((c) => [b.first + c.i - b.cells[0].i, b.top - y, c.x, c.w, b.h].join()));
  let changed = 0;
  for (const part of [0.6, 0.97, 0.2]) {
    let wall = lay(), y = Math.round(wall.total * part);
    for (let step = 0; step < 120; step++) {
      y += part > 0.9 ? -9 : 9;
      for (const b of seen(wall, y, NEAR)) for (let n = b.first; n <= b.last; n++) known.add(n); // their pictures came
      const was = at(wall, y), keep = seen(wall, y), next = lay(keep);
      y += next.blocks.find((b) => b.cells && b.first === keep[0].first).top - keep[0].top;
      assert.deepEqual(at(next, y), was, `step ${step} after a pull to ${part}`);
      changed += Number(next.total !== wall.total);
      wall = next;
    }
    assert.equal(wall.blocks.filter((b) => b.cells).reduce((n, b) => n + b.cells.length, 0), 5000, "no picture is lost or shown twice");
  }
  assert.ok(changed > 20, "the wall was laid out anew only " + changed + " times");
});

test("the tiles that wait are drawn where they will stand", () => {
  const { blocks } = stack([{ n: 12 }], () => 1.5, 1000, 200, 8, 14), rows = blocks.slice(1), d = outline(rows, rows[0].top, 14);
  const starts = [...d.matchAll(/M([\d.]+) ([\d.]+)h/g)].map((m) => [+m[1] - 14, +m[2]]);
  assert.deepEqual(starts, rows.flatMap((b) => b.cells.map((c) => [c.x, b.top - rows[0].top])));
  assert.equal(d.split("z").length - 1, starts.length, "each box is closed");
  assert.equal(outline([], 0, 14), "");
});

test("a picture that comes back beside a kept row leaves no hole", () => {
  const wall = (n, keep = []) => stack([{ n }], () => 4 / 3, 1200, 200, 8, 14, keep).blocks.filter((b) => b.cells), ends = (b) => b.cells.at(-1).x + b.cells.at(-1).w;
  // Six in a month, the first two leave and come back one by one, as with Undo. The rows on the screen are kept each time.
  const back = (rows) => rows.map((b) => ({ ...b, first: b.first + 1, last: b.last + 1, cells: b.cells.map((c) => ({ ...c, i: c.i + 1 })) }));
  let rows = wall(4);
  for (const n of [5, 6]) {
    rows = wall(n, back(rows));
    assert.deepEqual(rows.flatMap((b) => b.cells.map((c) => c.i)), Array.from({ length: n }, (_, i) => i));
    assert.ok(rows.slice(0, -1).every((b) => ends(b) === 1200), `with ${n}: ${rows.map(ends)}`);
  }
  // New ones after a short last row: it is not the last any more.
  const more = wall(12, wall(2));
  assert.ok(more.slice(0, -1).every((b) => ends(b) === 1200), `${more.map(ends)}`);
  // A full row with full rows above it stays, tile for tile.
  const many = wall(40), keep = many.slice(2, 4);
  assert.deepEqual(wall(41, keep).filter((b) => b.first === keep[0].first)[0].cells, keep[0].cells);
});

test("an even grid: one size for every tile, also in the last row and in each month, and all lie in it once", () => {
  const { blocks } = stack([{ n: 11, head: 52 }, { n: 1, head: 52 }, { n: 30, head: 52 }], () => 0.5, 1358, 200, 8, 14, [{ top: 60, h: 90, k: 0, first: 0, last: 1, cells: [{ i: 0, x: 0, w: 90 }, { i: 1, x: 98, w: 90 }] }], 16 / 9);
  const rows = blocks.filter((b) => b.cells), cells = rows.flatMap((b) => b.cells.map((c) => ({ ...c, h: b.h })));
  assert.equal(cells.length, 42);
  for (const c of cells) assert.deepEqual([c.w, c.h, c.x], [cells[0].w, cells[0].h, (c.i % 4) * (cells[0].w + 8)]);
  assert.ok(Math.abs(cells[3].x + cells[3].w - 1358) < 0.01, "the grid ends at the right edge");
  assert.ok(Math.abs(cells[0].w / cells[0].h - 16 / 9) < 0.02);
  assert.deepEqual([rows[0].first, rows[2].last, rows[3].first, rows.at(-1).last], [0, 10, 11, 41]);
  assert.deepEqual([grid(3, 0, 200, 8, 1), grid(0, 900, 200, 8, 1), grid(3, 60, 200, 8, 1).length], [[], [], 3]);
});

test("a picture of nearly the tile's shape fills it, a phone's long one is shown whole", () => {
  assert.deepEqual([undefined, 16 / 9, 16 / 10, 1.9].map((r) => fills(r, 16 / 9)), [true, true, true, true]);
  assert.deepEqual([0.46, 1, 4 / 3, 21 / 9].map((r) => fills(r, 16 / 9)), [false, false, false, false]);
});
