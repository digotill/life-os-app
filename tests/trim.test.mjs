// Photos > Review: what stands in each part, and where to go on (media/trim-logic.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { BIGGEST, biggest, from, inOrder, longest, noted, sizeOf } from "../src/lib/media/trim-logic.ts";

const c = (key, size, live) => ({ key, path: `P/${key}`, size, ...(live && { live: { path: `P/${key}.mov`, size: live } }) });

test("the biggest come first, a live photo counts with its film, and the list ends", () => {
  const l = [c("a", 5), c("b", 1, 9), c("c", 7)];
  assert.deepEqual(biggest(l).map((x) => x.key), ["b", "c", "a"]);
  assert.equal(sizeOf(l[1]), 10);
  assert.equal(biggest(Array.from({ length: BIGGEST + 5 }, (_, i) => c(`${i}`, i))).length, BIGGEST);
  assert.deepEqual(l.map((x) => x.key), ["a", "b", "c"], "the list of the page keeps its order");
});

test("only long films, the longest first, and never a live photo", () => {
  const secs = new Map([["a", 59], ["b", 60], ["c", 700], ["d", 900]]);
  assert.deepEqual(longest([c("a", 1), c("b", 1), c("c", 1), c("d", 1, 1), c("e", 1)], secs).map((x) => x.key), ["c", "b"]);
});

test("a group keeps the order of the finder, without what is gone", () => {
  const by = new Map([c("a", 1), c("b", 1)].map((x) => [x.key, x]));
  assert.deepEqual(inOrder(by, ["b", "gone", "a", "b"]).map((x) => x.key), ["b", "a"]);
});

test("it goes on where he stopped, and from the start when that photo is gone", () => {
  const l = [c("a", 1), c("b", 1)];
  assert.deepEqual([from(l, "b"), from(l, "gone"), from(l, undefined), from([], "a")], [1, 0, 0, 0]);
  assert.deepEqual([noted('{"all":"b","size":3}'), noted("[1]"), noted("no"), noted(null)], [{ all: "b" }, {}, {}, {}]);
});
