import { test } from "node:test";
import assert from "node:assert/strict";
import { fromTo, sameShape, spring, turned } from "../src/lib/shell/grow.ts";

const card = { left: 100, top: 300, width: 200, height: 100 }, page = { left: 50, top: 80, width: 1000, height: 800 };

test("a box starts exactly over the card it grows from", () => {
  const { x, y, w, h } = fromTo(card, page);
  assert.deepEqual([page.left + x, page.top + y, page.width * w, page.height * h], [100, 300, 200, 100]);
});

test("a cover flies on a spring, and turns round where it is and with the speed it has", () => {
  const S = { k: 330, z: 0.84 }, out = spring(S);
  assert.equal(out[0], 0);
  assert.equal(out.at(-1), 1);
  assert.ok(out.length > 18 && out.length < 40, `${out.length} frames`);
  assert.ok(Math.max(...out) > 1 && Math.max(...out) < 1.02, "it goes past its place by a hair");
  // On the way from the card to the page, back to the card: the same speed in pixels, on the shorter way.
  const n = 0.4, v = 3, keys = Object.keys(card), at = Object.fromEntries(keys.map((k) => [k, card[k] + (page[k] - card[k]) * n])), back = turned(card, page, v, at, card);
  for (const k of keys) assert.ok(Math.abs(back * (card[k] - at[k]) - v * (page[k] - card[k])) < 1e-6, k);
  assert.ok(spring(S, 0, back)[1] < 0, "it still goes on for a moment");
  assert.equal(turned(card, page, 9, page, page), 0, "it is there already");
});

test("only a picture of the same shape flies as itself", () => {
  assert.ok(sameShape({ ...card, width: 120, height: 180 }, { ...card, width: 240, height: 361 }));
  assert.ok(!sameShape(card, page));
});
