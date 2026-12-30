import test from "node:test";
import assert from "node:assert/strict";
import { first, fits, words, WORDS } from "../src/lib/typing/cap-logic.ts";

test("words are counted, and dense text without spaces counts by its letters", () => {
  assert.equal(words("one two\nthree"), 3);
  assert.equal(words(""), 0);
  assert.equal(words("漢".repeat(80_000)), 10_000);
  assert.ok(words("a b ".repeat(10_000)) > WORDS);
});
test("the first words keep their lines, and no letter is cut in half", () => {
  assert.equal(first("one two\nthree four", 3), "one two\nthree");
  const cut = first("😀".repeat(1000), 3);
  assert.equal(cut, cut.toWellFormed());
  assert.ok(cut.length <= 24);
});
test("a field of one line says when not all of it fits", () => {
  assert.deepEqual(fits("milk\nbread", 100), { part: "milk bread", all: true });
  assert.deepEqual(fits("abcdef", 4), { part: "abcd", all: false });
  assert.deepEqual(fits("abc", 0), { part: "", all: false });
  assert.equal(fits("x".repeat(9e6), 10).all, false);
});
