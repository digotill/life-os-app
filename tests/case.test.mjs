// Run: npm test. The case of a cover: how far its front stands open, and how long that takes.
import { test } from "node:test";
import assert from "node:assert/strict";
import { front, spineOf, PACE } from "../src/lib/media/case.ts";
import { spring } from "../src/lib/media/unfold.ts";

const said = (s) => s.match(/^perspective\((\d+)px\) translateX\((-?[\d.]+)px\) rotateY\((-?[\d.]+)deg\)$/).slice(1).map(Number);
test("shut it lies flat in its place, open its front stands 35 degrees beside a spine of 14 px", () => {
  assert.deepEqual(said(front(190, 0)).slice(1).map(Math.abs), [0, 0]);
  assert.deepEqual(said(front(190, 1)).slice(1), [14, -35]);
});
test("a small cover in a line has a small spine", () => { assert.equal(spineOf(38), 3.8); assert.equal(spineOf(150), 14); });
test("it takes about 320 ms", () => { for (const s of [spring(0, 0, 1, PACE), spring(1, 0, 0, PACE)]) assert.ok(Math.abs(s.ms - 320) <= 32, `${s.ms}`); });
