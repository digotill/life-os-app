// The map of the notes: it comes to rest, linked notes lie close, and thousands of them are worked out in time.
import test from "node:test";
import assert from "node:assert/strict";
import { Graph } from "../src/lib/mind/graph.ts";
import { groupOf, linksIn } from "../src/lib/mind/brain-logic.ts";

const settle = (g) => { let n = 0; while (!g.still && n < 2000) { g.tick(); n++; } return n; };
const far = (g, a, b) => Math.hypot(g.at[2 * a] - g.at[2 * b], g.at[2 * a + 1] - g.at[2 * b + 1]);

test("linked notes lie closer than others, and none lie on each other", () => {
  const n = 60, links = [];
  for (let i = 1; i < 20; i++) links.push(0, i);
  const g = new Graph(n, Uint32Array.from(links), Uint16Array.from({ length: n }, (_, i) => (i < 20 ? 0 : 1)));
  assert.ok(settle(g) < 400);
  let near = 0, other = 0, least = Infinity;
  for (let i = 1; i < 20; i++) near += far(g, 0, i) / 19;
  for (let i = 20; i < n; i++) other += far(g, 0, i) / 40;
  for (let a = 0; a < n; a++) for (let b = 0; b < a; b++) least = Math.min(least, far(g, a, b));
  assert.ok(near < other / 2, `${near} ${other}`);
  assert.ok(least > 6, `${least}`);
  assert.ok(g.at.every(Number.isFinite));
});

test("the same notes give the same map, a known place is kept, and a new note comes to its folder", () => {
  const make = (n, at) => new Graph(n, Uint32Array.from([0, 1]), new Uint16Array(n), at);
  const a = make(5), b = make(5);
  settle(a); settle(b);
  assert.deepEqual(a.at, b.at);
  const at = new Float32Array(12).fill(NaN);
  at.set(a.at);
  const c = make(6, at);
  assert.deepEqual(c.at.slice(0, 10), a.at);
  assert.ok(Number.isFinite(c.at[10]) && Math.hypot(c.at[10], c.at[11]) < 100);
});

test("no notes, one note, and notes on one spot", () => {
  settle(new Graph(0, new Uint32Array(), new Uint16Array()));
  settle(new Graph(1, new Uint32Array(), new Uint16Array(1)));
  const g = new Graph(40, new Uint32Array(), new Uint16Array(40), new Float32Array(80));
  settle(g);
  assert.ok(g.at.every(Number.isFinite) && far(g, 0, 39) > 1);
});

test("5,000 notes are worked out fast enough", () => {
  const n = 5000, links = Uint32Array.from({ length: 16000 }, (_, i) => (i % 2 ? (i * 7919) % n : (i * 31) % n));
  const g = new Graph(n, links, Uint16Array.from({ length: n }, (_, i) => i % 40)), from = performance.now();
  for (let i = 0; i < 20; i++) g.tick();
  const ms = (performance.now() - from) / 20;
  assert.ok(ms < 120, `${ms} ms a step`);
  console.log(`${ms.toFixed(1)} ms a step`);
});

test("a link shows once, and not for a note that went", () => {
  const pages = ["N/b.md", "N/a.md"].map((file) => ({ file }));
  assert.deepEqual(linksIn(pages, { files: ["N/a.md", "N/b.md", "N/gone.md"], links: [[0, 1], [1, 0], [0, 2], [0, 0]] }), [[0, 1]]);
  assert.equal(groupOf("Notes/Private/rules"), "Notes/Private");
});

test("loose notes gather by their folder, and the folders of one place stay near each other", () => {
  const n = 80, group = Uint16Array.from({ length: n }, (_, i) => i % 4), g = new Graph(n, new Uint32Array(), group, undefined, Uint16Array.from([0, 1, 0, 1]));
  settle(g);
  const mid = [0, 1, 2, 3].map((k) => [0, 1].map((d) => { let s = 0; for (let i = k; i < n; i += 4) s += g.at[2 * i + d]; return s / 20; })), apart = (a, b) => Math.hypot(mid[a][0] - mid[b][0], mid[a][1] - mid[b][1]);
  for (let i = 0; i < n; i++) assert.equal([0, 1, 2, 3].map((k) => [Math.hypot(g.at[2 * i] - mid[k][0], g.at[2 * i + 1] - mid[k][1]), k]).sort((a, b) => a[0] - b[0])[0][1], group[i]);
  assert.ok(apart(0, 2) + apart(1, 3) < apart(0, 1) + apart(2, 3) + 1 || apart(0, 2) + apart(1, 3) < apart(0, 3) + apart(1, 2) + 1);
});
