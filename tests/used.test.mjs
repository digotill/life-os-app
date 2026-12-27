import test from "node:test";
import assert from "node:assert/strict";
import { noted, settled } from "../src/lib/used-logic.ts";

const u = (id, at) => ({ id, at });

test("a page opens with what was used last on top, and keeps that order until it opens again", () => {
  const first = settled([], [u("a", 1), u("b", 3), u("c", 2)], true);
  assert.deepEqual(first, ["b", "c", "a"]);
  // "a" is used now: nothing moves under the hand.
  assert.equal(settled(first, [u("a", 9), u("b", 3), u("c", 2)], false), first);
  // Two new ones come on top, the newest first. One that was put away keeps its place, for Undo.
  assert.deepEqual(settled(first, [u("a", 9), u("c", 2), u("d", 10), u("e", 11)], false), ["e", "d", "b", "c", "a"]);
  assert.deepEqual(settled(first, [u("a", 9), u("b", 3), u("c", 2)], true), ["a", "b", "c"]);
});

test("files with the same time keep the order they came in", () => {
  assert.deepEqual(settled([], [u("Bread", 5), u("Milk", 5), u("Apples", 5)], true), ["Bread", "Milk", "Apples"]);
});

test("the times on this PC keep the newest ones only", () => {
  let t = {};
  for (let i = 0; i < 6; i++) t = noted(t, `n${i}`, i, 3);
  assert.deepEqual(Object.keys(t).sort(), ["n3", "n4", "n5"]);
  assert.deepEqual(noted(t, "n3", 9, 3), { n5: 5, n4: 4, n3: 9 });
});
