import test from "node:test";
import assert from "node:assert/strict";
import { edgeSpeed, flick } from "../src/lib/ui/dragscroll.ts";

test("edgeSpeed scrolls only near the edges, faster further out", () => {
  assert.equal(edgeSpeed(400, 100, 800), 0);
  assert.ok(edgeSpeed(150, 100, 800) < 0);
  assert.ok(edgeSpeed(40, 100, 800) < edgeSpeed(150, 100, 800));
  assert.ok(edgeSpeed(780, 100, 800) > 0);
  assert.equal(edgeSpeed(-9999, 100, 800), -1800);
});

test("a row let go glides at the speed of the last moves, not after a rest", () => {
  assert.equal(flick([[0, 500], [50, 400]], 60), -2);
  assert.equal(flick([[0, 500], [50, 400]], 400), 0);
  assert.equal(flick([[0, 0], [10, 900]], 10), 6);
  assert.equal(flick([[5, 100]], 5), 0);
});
