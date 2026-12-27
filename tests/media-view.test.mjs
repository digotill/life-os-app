// The big views of Media: which way Tab goes, and which pictures are held ahead.
import test from "node:test";
import assert from "node:assert/strict";
import { ringStep } from "../src/lib/media/dialog.ts";
import { change, shorter } from "../src/lib/media/ahead.ts";

test("Tab goes round inside a big view", () => {
  assert.equal(ringStep(-1, 3, false), 0); // from the view itself to its first button
  assert.equal(ringStep(-1, 3, true), 2);
  assert.equal(ringStep(2, 3, false), 0);
  assert.equal(ringStep(0, 3, true), 2);
  assert.equal(ringStep(1, 3, false), 2);
  assert.equal(ringStep(-1, 0, false), -1); // nothing to go to: the view keeps the focus
});

test("only the pictures beside the one on show are held", () => {
  assert.deepEqual(change([], ["a", "b", ""]), { drop: [], load: ["a", "b"] });
  assert.deepEqual(change(["a", "b", "c"], ["b", "c", "d"]), { drop: ["a"], load: ["d"] });
  assert.deepEqual(change(["a"], []), { drop: ["a"], load: [] }); // private photos: nothing stays
  // Two stand side by side: what one reads ahead leaves the other alone, but the lock still takes all.
  assert.deepEqual(change(["mine", "new"], ["new", "next"], new Set(["mine", "new"])), { drop: [], load: ["next"] });
  assert.deepEqual(change(["mine"], [], new Set(["mine"])), { drop: ["mine"], load: [] });
});

test("a picture longer than the screen is kept at the length of the screen", () => {
  assert.deepEqual(shorter(4032, 3024), { resizeWidth: 2880 });
  assert.deepEqual(shorter(3024, 4032), { resizeHeight: 2880 });
  assert.equal(shorter(2880, 1920), undefined); // shown as it is
});
