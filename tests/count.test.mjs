// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { isNew, mix } from "../src/lib/count.ts";

test("numbers count between two values and keep their text", () => {
  assert.equal(mix("7", [], 0), "0");
  assert.equal(mix("7", [], 1), "7");
  assert.equal(mix("3/9", [], 0.5), "2/5"); // 1.5 and 4.5 round half up
  assert.equal(mix("1h 30m", ["1", "0"], 0.5), "1h 15m");
});

test("thousands and decimals stay formatted", () => {
  assert.equal(mix("1,200", [], 1), "1,200");
  assert.equal(mix("12.5", [], 0), "0.0");
  assert.equal(mix("£1,000.50", ["0"], 0.5), "£500.25");
});

test("a number counts up once on a page, a new one counts again", () => {
  assert.deepEqual([isNew("/money", "£5"), isNew("/money", "£5"), isNew("/fitness", "£5"), isNew("/money", "£6")], [true, false, true, true]);
});
