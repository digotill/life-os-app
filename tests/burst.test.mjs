import test from "node:test";
import assert from "node:assert/strict";
import { fold, momentsOf } from "../src/lib/media/burst-logic.ts";

const wall = [..."abcdef"].map((key) => ({ key, path: `${key}.jpg` })), names = (l) => l.map((c) => c.key).join("");

test("a burst is one tile with its number, and all of it when it is open", () => {
  const of = momentsOf([["e", "b", "c"], ["f"]]);
  const shut = fold(wall, of, new Set());
  assert.equal(names(shut.items), "abdf");
  assert.equal(names(shut.all), "abcedf"); // the large view goes through every shot
  assert.deepEqual([...shut.tiles], [["b.jpg", { id: "e", n: 3, open: false, rest: ["c.jpg", "e.jpg"] }]]);
  const open = fold(wall, of, new Set(["e"]));
  assert.equal(names(open.items), "abcedf"); // side by side, nothing is lost
  assert.equal(open.tiles.get("b.jpg").open, true);
});

test("a photo in two bursts shows once, and one shot that is left is a photo like any other", () => {
  const of = momentsOf([["a", "b"], ["b", "c"]]);
  assert.equal(names(fold(wall, of, new Set()).items), "acdef");
  const left = fold(wall.slice(1), of, new Set());
  assert.equal(names(left.items), "bcdef");
  assert.equal(left.tiles.size, 0);
});
