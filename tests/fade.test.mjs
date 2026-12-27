import { test } from "node:test";
import assert from "node:assert/strict";
import { fadeLevel } from "../src/lib/fade.ts";

test("fade in starts quiet and ends at the slider", () => {
  assert.equal(fadeLevel(0, 60, 0, false), 0);
  assert.ok(fadeLevel(0, 60, 0.1, false) < 1, "the first tenth stays under 1%");
  assert.equal(fadeLevel(0, 60, 1, false), 60);
  assert.equal(fadeLevel(0, 60, 2, false), 60);
});

test("fade out drops fast, then lands softly at 0", () => {
  assert.ok(fadeLevel(60, 0, 0.5, true) < 20);
  assert.ok(fadeLevel(60, 0, 0.95, true) > 0);
  assert.equal(fadeLevel(60, 0, 1, true), 0);
});
