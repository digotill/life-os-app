// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { idsOf, inSection, parseProgress, place, hoursLabel } from "../src/lib/media/logic.ts";

const e = (o) => ({ section: "Watching", line: 0, raw: "", title: "t", tag: "show", progress: null, hours: null, rating: 0, date: null, extra: [], ...o });

test("filters by section and chip", () => {
  const all = [e({}), e({ tag: "movie" }), e({ section: "Watched", date: "2026-02-01" }), e({ section: "Watched", date: "2025-12-31" })];
  assert.equal(inSection(all, "Watching").length, 2);
  assert.equal(inSection(all, "Watching", "movie").length, 1);
});

test("progress labels", () => {
  assert.deepEqual(parseProgress("S2E10"), [2, 10]);
  assert.equal(parseProgress("S2"), null);
  assert.equal(place("S2E10"), "S2 · E10");
  assert.equal(place(null), "S1 · E1");
});

test("hours", () => {
  assert.equal(hoursLabel(40.50), "40.5h");
  assert.equal(hoursLabel(null), "");
});

import { nextToSharpen, tileSize, toDrop, toMake } from "../src/lib/media/lib-logic.ts";

test("preview queue: newest first, skips done and failed, drops what left the screen", () => {
  const l = [{ key: "a", thumb: "", cloud: false }, { key: "b", thumb: "x", cloud: false }, { key: "c", thumb: "", cloud: false }, { key: "d", thumb: "", cloud: false }, { key: "e", thumb: "", cloud: true }];
  assert.deepEqual([...toMake(l, new Set()).keys()], ["a", "c", "d"], "online-only files are never opened");
  assert.deepEqual([...toMake(l, new Set(["a", "c"])).keys()], ["d"]);
  const asked = new Map([["a", true], ["c", true], ["d", false]]);
  assert.deepEqual(toDrop(asked, new Map([["c", 1]])), ["a"], "one that nobody had in view is not taken back");
  assert.equal(tileSize("l"), "l");
  assert.equal(tileSize("zzz"), "m");
});

test("only an old small preview that is on screen gets sharper", () => {
  const small = new Map([["a", { key: "a" }], ["b", { key: "b" }]]);
  assert.equal(nextToSharpen(small, new Set(["x", "b"])).key, "b");
  assert.equal(nextToSharpen(small, new Set(["x"])), undefined);
});

test("a line keeps its name when one above it goes", () => {
  const all = [e({ title: "A", line: 3 }), e({ title: "B", line: 4 }), e({ title: "B", line: 5 }), e({ title: "B", line: 6, tag: "movie" })], was = idsOf(all);
  assert.equal(new Set(all.map(was)).size, 4);
  const less = all.slice(1).map((x) => ({ ...x, line: x.line - 1 })), now = idsOf(less);
  assert.deepEqual(less.map(now), all.slice(1).map(was));
});
