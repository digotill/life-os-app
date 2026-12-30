import test from "node:test";
import assert from "node:assert/strict";
import { cutOf, pull, same, turnLeft, turnRight, WHOLE } from "../src/lib/media/crop-logic.ts";
import { barAt, scrollFor } from "../src/lib/media/lib-logic.ts";

const near = (a, b) => { for (const k of ["x", "y", "w", "h"]) assert.ok(Math.abs(a[k] - b[k]) < 1e-9, `${k}: ${a[k]} and ${b[k]}`); };
const least = { w: 0.1, h: 0.1 };

test("a pull moves only the sides it holds, and stays in the picture", () => {
  near(pull(WHOLE, "nw", 0.2, 0.3, least), { x: 0.2, y: 0.3, w: 0.8, h: 0.7 });
  near(pull(WHOLE, "se", -0.25, -0.5, least), { x: 0, y: 0, w: 0.75, h: 0.5 });
  near(pull(WHOLE, "e", 0.5, 0.5, least), WHOLE); // not past the edge
  near(pull({ x: 0.2, y: 0.2, w: 0.5, h: 0.5 }, "w", 0.9, 0, least), { x: 0.6, y: 0.2, w: 0.1, h: 0.5 }); // not smaller than the least, the other side stands
  near(pull({ x: 0.2, y: 0.2, w: 0.5, h: 0.5 }, "", 0.9, -0.9, least), { x: 0.5, y: 0, w: 0.5, h: 0.5 }); // all of it moves, its size stays
  near(pull({ x: 0, y: 0, w: 0.05, h: 0.5 }, "s", 0, 0.1, least), { x: 0, y: 0, w: 0.05, h: 0.6 }); // one that is small already does not jump
});

test("a quarter turn takes the frame along", () => {
  const f = { x: 0.1, y: 0.2, w: 0.3, h: 0.4 };
  near(turnRight(f), { x: 0.4, y: 0.1, w: 0.4, h: 0.3 });
  near(turnLeft(turnRight(f)), f);
  let g = f; for (let i = 0; i < 4; i++) g = turnRight(g);
  near(g, f);
});

test("the new picture has whole pixels and never reaches outside", () => {
  assert.deepEqual(cutOf(4000, 3000, 0, WHOLE), { x: 0, y: 0, w: 4000, h: 3000 });
  assert.deepEqual(cutOf(4000, 3000, 1, WHOLE), { x: 0, y: 0, w: 3000, h: 4000 });
  assert.deepEqual(cutOf(101, 51, 0, { x: 0.5, y: 0.5, w: 0.5, h: 0.5 }), { x: 51, y: 26, w: 50, h: 25 });
  assert.ok(same(0, WHOLE) && same(4, WHOLE) && !same(1, WHOLE) && !same(0, { ...WHOLE, w: 0.9 }));
});

test("the scroll bar and the page say the same place", () => {
  assert.equal(barAt(0, 800, 800, 600), undefined); // nothing to scroll
  assert.deepEqual(barAt(0, 1600, 800, 600), { h: 300, y: 0, part: 0 });
  assert.deepEqual(barAt(800, 1600, 800, 600), { h: 300, y: 300, part: 1 });
  const b = barAt(500_000, 1_000_800, 800, 600); // 30,000 photos: the bar stays big enough to hold
  assert.deepEqual(b, { h: 48, y: 276, part: 0.5 });
  assert.equal(scrollFor(b.y, b.h, 1_000_800, 800, 600), 500_000);
  assert.equal(scrollFor(-50, 48, 1_000_800, 800, 600), 0);
  assert.equal(scrollFor(9999, 48, 1_000_800, 800, 600), 1_000_000);
});
