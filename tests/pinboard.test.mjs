import test from "node:test";
import assert from "node:assert/strict";
import { arrange, depth, kept, lines, noteBox, printBox, torn, turnOf, WIDE, NARROW } from "../src/lib/projects/pinboard.ts";

const words = ["Slow mornings. Strong body.", "A home that feels like a hug", "Lisbon, Kyoto, Amalfi", "My own creative business", "Sea", "x".repeat(300), "Read more, scroll less", "Say no sooner"];
const all = [...words.map((what) => ({ what, ...noteBox(what) })), ...[0.66, 1.5, 1, 0.75, 1.78, 3.2, 0.2].map((r, i) => ({ what: `vision/${i}.jpg`, ...printBox(r, `vision/${i}.jpg`, i % 2 === 0) }))];
const over = (p, a, q, b) => Math.min(Math.min(a.x + p.w, b.x + q.w) - Math.max(a.x, b.x), Math.min(a.y + p.h, b.y + q.h) - Math.max(a.y, b.y));

for (const wide of [WIDE, NARROW]) test(`every piece hangs on a board ${wide} wide, over the next one by a few units at most`, () => {
  const at = arrange(all, [], wide);
  all.forEach((p, i) => {
    assert.ok(at[i].x >= 0 && at[i].x + p.w <= wide && at[i].y >= 0, `${p.what.slice(0, 20)} hangs over the edge`);
    for (let k = 0; k < i; k++) assert.ok(over(p, at[i], all[k], at[k]) <= 13, `${i} covers ${k}`);
  });
  if (wide === WIDE) assert.ok(all.some((p, i) => all.some((q, k) => k < i && over(p, at[i], q, at[k]) > 0)), "nothing lies over anything");
  assert.ok(depth(all, at) > 300);
});

test("an emoji and a short word have the room they need on one line", () => {
  for (const [text, em] of [["🎉🎉🎉", 3 * 1.37], ["Go 🇯🇵", 2.4 * 0.6 + 1.6], ["Sea", 1.8]]) {
    const b = noteBox(text);
    assert.ok(b.w - 60 >= em * b.size, `${text}: ${b.w}`);
    assert.equal(b.h, Math.round(b.size * 1.18 + 58), `${text} is one line`);
  }
  assert.equal(lines("👩‍👩‍👧", 3), 1, "a family is one sign");
});

test("a new piece moves none of the others, and the same board comes out twice", () => {
  assert.deepEqual(arrange(all.slice(0, 9), []), arrange(all, []).slice(0, 9));
  assert.deepEqual(arrange(all, []), arrange(all, []));
});

test("a saved place stands, a piece without one goes round it, and the last place is in front", () => {
  const at = arrange(all, [{ x: 500, y: 700, what: "Sea" }, { x: 40, y: 50, what: words[0] }, { x: 9, y: 9, what: "gone" }]);
  assert.deepEqual([at[4].x, at[4].y], [500, 700]);
  assert.deepEqual([at[0].x, at[0].y], [40, 50]);
  assert.ok(at[0].z > at[4].z);
  for (let i = 1; i < all.length; i++) assert.ok(over(all[i], at[i], all[0], at[0]) <= 13);
  assert.deepEqual(kept(all, at).slice(0, 2), [{ x: 500, y: 700, what: "Sea" }, { x: 40, y: 50, what: words[0] }]);
  assert.deepEqual(arrange(all, kept(all, at)).map(({ x, y }) => [x, y]), at.map(({ x, y }) => [x, y]), "saved and read, all hangs where it hung");
});

test("a place outside a board comes back onto it, and two pieces with the same words each have one", () => {
  const two = [{ what: "Sea", w: 200, h: 90 }, { what: "Sea", w: 200, h: 90 }];
  const at = arrange(two, [{ x: 3000, y: -50, what: "Sea" }, { x: 100, y: 300, what: "Sea" }]);
  assert.deepEqual(at.map(({ x, y }) => [x, y]), [[1020, 0], [100, 300]]);
});

test("the turn, the size and the torn edge come from the piece alone", () => {
  for (const p of all) {
    assert.equal(turnOf(p.what), turnOf(p.what));
    assert.ok(Math.abs(turnOf(p.what)) >= 0.7 && Math.abs(turnOf(p.what)) <= 2.8);
    assert.equal(torn(p.w, p.h, p.what), torn(p.w, p.h, p.what));
    for (const [x, y] of torn(p.w, p.h, p.what).slice(1, -1).split("L").map((s) => s.split(" ").map(Number))) assert.ok(x >= 0 && x <= p.w && y >= 0 && y <= p.h);
  }
  assert.notEqual(turnOf("a"), turnOf("b"));
});

test("a photo keeps its shape, words get room", () => {
  const p = printBox(1.5, "vision/a.jpg", false);
  assert.ok(Math.abs((p.w - 22) / p.pic - 1.5) < 0.02);
  assert.equal(lines("one two three", 7), 2);
  assert.equal(lines("abcdefghij", 4), 3);
  assert.ok(noteBox("Sea").w >= 120 && noteBox("w".repeat(5000)).w <= 490);
});

test("on a phone no piece lies over another, so each x can be pressed", () => {
  const p = Array.from({ length: 12 }, (_, i) => ({ what: `w${i}`, ...(i % 2 ? noteBox("A home that feels like a hug") : printBox(1.2, `w${i}`, true, 0.62)) }));
  const at = arrange(p, [], NARROW);
  at.forEach((a, i) => at.slice(0, i).forEach((b, k) => assert.ok(Math.min(a.x + p[i].w, b.x + p[k].w) <= Math.max(a.x, b.x) || Math.min(a.y + p[i].h, b.y + p[k].h) <= Math.max(a.y, b.y), `${i} over ${k}`)));
});

test("two notes with the same words keep each their own place, in any order of front and back", () => {
  const p = [{ what: "Sea", w: 100, h: 80 }, { what: "Sea", w: 100, h: 80 }, { what: "Sun", w: 100, h: 80 }];
  for (const z of [[1, 2, 3], [2, 1, 3], [9, 1, 2], [3, 2, 1]]) {
    const at = [{ x: 10, y: 0, z: z[0] }, { x: 700, y: 300, z: z[1] }, { x: 400, y: 100, z: z[2] }], back = arrange(p, kept(p, at));
    assert.deepEqual(back.map(({ x, y }) => [x, y]), at.map(({ x, y }) => [x, y]), `${z}`);
  }
});
