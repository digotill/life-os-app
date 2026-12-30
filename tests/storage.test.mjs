// PC > Storage: where the blocks stand, the move into one, the bar, and the words.
import assert from "node:assert/strict";
import { test } from "node:test";
import { BLOCKS, SMALL, columns, cut, crumb, far, hidden, hole, holds, inApps, inner, lines, made, next, outer, picture, pieces, place, places, sentence, share, warns } from "../src/lib/pc/storage-logic.ts";

const GB = 1024 ** 3;
const item = (key, size, more = {}) => ({ key, chain: key, name: key, size: size * GB, files: 1, block: "documents", path: `C:\\${key}`, app: null, cloud: false, closed: false, why: null, ...more });
const area = (r) => r.w * r.h;

test("each block has its share of the room, and none lies on another", () => {
  const items = [60, 30, 20, 12, 9, 6, 4, 2, 1].map((size, i) => ({ key: `k${i}`, size }));
  for (const [w, h] of [[1200, 500], [360, 520]]) {
    const at = places(lines(items, w, h), items, w, h), all = [...at.values()];
    items.forEach((i) => assert.ok(Math.abs(area(at.get(i.key)) - (i.size / 144) * w * h) < 1, i.key));
    for (const r of all) assert.ok(r.x >= -0.01 && r.y >= -0.01 && r.x + r.w <= w + 0.01 && r.y + r.h <= h + 0.01);
    for (const a of all) for (const b of all) if (a !== b) assert.ok(a.x + a.w <= b.x + 0.01 || b.x + b.w <= a.x + 0.01 || a.y + a.h <= b.y + 0.01 || b.y + b.h <= a.y + 0.01);
    assert.ok(Math.max(...all.map((r) => Math.max(r.w / r.h, r.h / r.w))) < 4);
  }
  assert.deepEqual(lines([], 100, 100), []);
});

test("what is too narrow to press goes to the smaller things", () => {
  const parts = [100, 50, 20, 3, 0.4, 0.3, 0.2].map((s, i) => item(`p${i}`, s));
  const p = picture({ parts, small: [2 * GB, 40] }, 1200, 500, 30);
  assert.ok(p.cells.every((c) => Math.min(c.rect.w, c.rect.h) >= 30));
  assert.deepEqual(p.few.map((f) => f.key), ["p4", "p5", "p6"].slice(-p.few.length));
  const rest = p.cells.find((c) => c.key === SMALL);
  assert.ok(Math.abs(rest.size - (2 + p.few.reduce((n, f) => n + f.size / GB, 0)) * GB) < 1 && rest.item === null);
  assert.equal(p.cells.reduce((n, c) => n + c.size, 0), 175.9 * GB);
  // A finger needs more.
  assert.ok(picture({ parts, small: [0, 0] }, 340, 500, 44).cells.every((c) => Math.min(c.rect.w, c.rect.h) >= 44));
  assert.deepEqual(picture({ parts: [], small: [0, 0] }, 340, 500, 44).cells, []);
});

test("each big block of a disk stays, however small it is", () => {
  const parts = [400, 120, 1, 0.01].map((s, i) => item(`b${i}`, s));
  const p = picture({ parts, small: [0, 0] }, 1200, 460, 40, 0.022);
  assert.equal(p.cells.length, 4);
  assert.ok(p.cells.every((c) => Math.min(c.rect.w, c.rect.h) > 40), JSON.stringify(p.cells.map((c) => c.rect)));
  assert.equal(p.cells[3].size, 0.01 * GB); // the number on it is true
});

test("while it grows the blocks keep their neighbours", () => {
  const at = (sizes, old) => picture({ parts: sizes.map(([k, s]) => item(k, s)).sort((a, b) => b.size - a.size), small: [0, 0] }, 1000, 500, 20, 0, old);
  const one = at([["a", 50], ["b", 30], ["c", 20], ["d", 10]]);
  const two = at([["a", 50], ["b", 30], ["c", 20], ["d", 24]], one.lines); // d is larger than c now
  assert.deepEqual(two.lines, one.lines);
  const far = at([["a", 5], ["b", 300], ["c", 2], ["d", 1]], one.lines);
  assert.notDeepEqual(far.lines, one.lines); // too narrow: it is shared out again
  assert.notDeepEqual(at([["a", 50], ["b", 30], ["c", 20], ["d", 10], ["e", 5]], one.lines).lines, one.lines);
});

test("during a look the big blocks stay in their columns", () => {
  for (const [w, h] of [[1200, 500], [340, 500]]) {
    const all = columns(w, h);
    assert.deepEqual(all.flatMap((l) => l.keys).sort(), Object.keys(BLOCKS).map((_, i) => `b${i + 1}`).sort());
    const see = (sizes) => picture({ parts: Object.entries(sizes).map(([k, s]) => item(k, s)), small: [0, 0] }, w, h, 30, 0.03, all, true);
    const one = see({ b2: 5, b11: 3 }), two = see({ b2: 300, b11: 20, b1: 2, b12: 40, b8: 1 });
    assert.equal(two.cells.length, 5);
    const x = (p, k) => p.cells.find((c) => c.key === k).rect;
    for (const p of [one, two]) assert.ok(w > h ? x(p, "b2").x < x(p, "b11").x : x(p, "b2").y < x(p, "b11").y);
    assert.ok(Math.min(...two.cells.map((c) => Math.min(c.rect.w, c.rect.h))) > 10);
  }
});

test("a block opens out of its place, and the way back is the same", () => {
  const w = 1000, h = 500, a = { x: 600, y: 100, w: 200, h: 100 }, b = { x: 0, y: 0, w: 600, h: 500 };
  assert.deepEqual(outer(a, a, w, h, 0), a);
  assert.deepEqual(outer(a, a, w, h, 1), { x: 0, y: 0, w, h });
  assert.deepEqual(outer(b, a, w, h, 0), b);
  assert.ok(outer(b, a, w, h, 1).x + outer(b, a, w, h, 1).w <= 0.01); // the neighbour is out of the view
  assert.deepEqual(inner({ x: 0, y: 0, w, h }, a, w, h, 0), a);
  assert.deepEqual(inner(b, a, w, h, 1), b);
  // All that is inside covers the pressed block at each moment.
  for (const x of [0, 0.3, 0.8]) { const i = inner({ x: 0, y: 0, w, h }, a, w, h, x), o = outer(a, a, w, h, x); for (const k of ["x", "y", "w", "h"]) assert.ok(Math.abs(i[k] - o[k]) < 0.01); }
  const cells = [{ key: "k", item: item("b1-aa", 1), size: 1, rect: a }, { key: SMALL, item: null, size: 1, rect: b }];
  assert.equal(hole(cells, "b1-aa-cc", w, h), a);
  assert.equal(hole(cells, "b1-ab", w, h), b);
  assert.equal(hole([], "x", w, h).w, 200);
  assert.ok(holds("", "b1") && holds("b1", "b1-a") && !holds("b1", "b10") && !holds(null, "b1"));
});

test("a cut has round corners and stays in the picture", () => {
  assert.equal(cut({ x: 10, y: 20, w: 100, h: 50 }, 400, 200), "inset(21.50px 291.50px 131.50px 11.50px round 10.00px)");
  assert.equal(cut({ x: 10, y: 20, w: 0, h: 0 }, 400, 200), "inset(20.00px 390.00px 180.00px 10.00px round 0.00px)");
});

test("the arrow keys go to the block beside", () => {
  const cells = picture({ parts: [50, 30, 20, 10].map((s, i) => item(`k${i}`, s)), small: [0, 0] }, 1000, 500, 20).cells;
  assert.equal(next(cells, "k0", 1, 0), "k1");
  assert.equal(next(cells, "k1", -1, 0), "k0");
  assert.equal(next(cells, "k0", -1, 0), null);
  assert.equal(next(cells, "gone", 1, 0), "k0");
});

test("the bar is the whole disk", () => {
  const d = { id: "C:", name: "", total: 1000 * GB, free: 400 * GB };
  const p = pieces({ blocks: [{ block: "apps", size: 300 * GB }, { block: "games", size: 0 }, { block: "rest", size: 250 * GB }], unseen: 50 * GB }, d);
  assert.deepEqual(p.map((x) => [x.key, Math.round(x.from * 100), Math.round(x.to * 100)]), [["apps", 0, 30], ["rest", 30, 55], ["unseen", 55, 60], ["free", 60, 100]]);
  assert.deepEqual(pieces({ blocks: [], unseen: 0 }, d).map((x) => x.name), ["In use", "Free"]);
  // More free than on the day of the look: nothing hangs over the end.
  assert.ok(pieces({ blocks: [{ block: "apps", size: 900 * GB }], unseen: 0 }, d).every((x) => x.from <= x.to && x.to <= 1));
});

test("the page says when, how much and what is missing", () => {
  const now = new Date(2026, 11, 24, 18, 0), at = (...d) => new Date(...d).getTime();
  assert.equal(made(at(2026, 11, 24, 9, 5), now), "today at 9:05");
  assert.equal(made(at(2026, 11, 23, 23, 50), now), "yesterday at 23:50");
  assert.equal(made(at(2026, 11, 14, 8, 0), now), "10 days ago");
  const s = { disks: [{ id: "C:", name: "", total: 1000 * GB, free: 400 * GB }], disk: "C:", at: at(2026, 11, 24, 9, 5), part: false, looking: null, blocks: [], unseen: 12 * GB, shut: 1841, charger: true, error: null };
  assert.equal(sentence(s, now), "Last checked today at 9:05.");
  assert.match(sentence({ ...s, looking: { bytes: 300 * GB, files: 12345, quiet: false } }, now), /^Looking: 12,345 files so far, 300 GB\.$/);
  assert.match(sentence({ ...s, at: 0, part: true }, now), /only a part/);
  assert.equal(far({ ...s, looking: { bytes: 300 * GB, files: 1, quiet: true } }), 0.5);
  assert.equal(far(s), 0);
  assert.equal(hidden(s), "Windows keeps 12 GB to itself.");
  assert.equal(hidden({ ...s, unseen: 5 }), "");
  assert.deepEqual([share(1, 1000), share(500, 1000), share(0, 1000), share(1, 0)], ["<1%", "50%", "0%", "0%"]);
  assert.equal(place("C:\\Users\\test\\a.txt"), "C:\\Users\\test");
  assert.equal(crumb({ chain: "", name: "C:", block: null }), "Disk C:");
  assert.equal(crumb({ chain: "b1", name: "", block: "apps" }), BLOCKS.apps.name);
});

test("the question names the size, the other computers and a full bin", () => {
  const a = { name: "x", folder: true, size: 2 * GB, files: 1200, cloud: false, crowded: false };
  assert.equal(warns(a), "2.0 GB, 1,200 files.");
  assert.match(warns({ ...a, cloud: true }), /other computers too/);
  assert.match(warns({ ...a, folder: false, crowded: true }), /^2\.0 GB\. The bin is nearly full/);
});

test("an app of the picture leads to itself among the apps, the block of all apps to the list", () => {
  assert.equal(inApps({ name: "Paint & Draw", app: "m64:Paint" }), "/pc/apps?app=Paint%20%26%20Draw");
  assert.equal(inApps({ name: "", app: null }), "/pc/apps");
});
