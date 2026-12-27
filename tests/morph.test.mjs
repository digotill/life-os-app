// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { fit, sameShape } from "../src/lib/viz/morph-logic.ts";

test("an old shape is read onto the new count of points", () => {
  assert.deepEqual(fit([0, 1], 3), [0, 0.5, 1]);
  assert.deepEqual(fit([0, 0.5, 1], 2), [0, 1]);
  assert.deepEqual(fit([], 3), [0, 0, 0]);
  assert.deepEqual(fit([4, 5], 2), [4, 5]);
  assert.deepEqual(fit([2, 4], 1), [2]);
  assert.ok(sameShape([1, 2], [1, 2]));
  assert.ok(!sameShape(undefined, []));
  assert.ok(!sameShape([1], [1, 2]));
});
