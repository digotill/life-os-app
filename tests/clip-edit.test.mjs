// Run: npm test. A shorter or smaller clip, and what a post on YouTube may say.
import { test } from "node:test";
import assert from "node:assert/strict";
import { frameOf, shapesFor, sizesFor, pullEnd, tenths, titleFor, postWrong } from "../src/lib/media/clip-edit-logic.ts";
import { clipName } from "../src/lib/media/names.ts";

test("a shape is the largest one in the middle", () => {
  const f = frameOf("tall", 1920, 1080);
  assert.ok(Math.abs((f.w * 1920) / (f.h * 1080) - 9 / 16) < 1e-9 && f.h === 1 && Math.abs(f.x * 2 + f.w - 1) < 1e-9);
  const g = frameOf("wide", 1728, 1080);
  assert.ok(g.w === 1 && Math.abs((g.w * 1728) / (g.h * 1080) - 16 / 9) < 1e-9);
  assert.deepEqual(frameOf("all", 1920, 1080), { x: 0, y: 0, w: 1, h: 1 });
  assert.deepEqual(shapesFor(1920, 1080), ["all", "square", "tall"]);
  assert.deepEqual(shapesFor(1728, 1080), ["all", "wide", "square", "tall"]);
});
test("only smaller sizes are offered", () => {
  assert.deepEqual(sizesFor(1080), [0, 720, 480]);
  assert.deepEqual(sizesFor(90), [0]);
});
test("the ends never cross and stay in the clip", () => {
  const s = { from: 2, to: 8 };
  assert.deepEqual(pullEnd(s, "from", 9, 10), { from: 7.5, to: 8 });
  assert.deepEqual(pullEnd(s, "from", -3, 10), { from: 0, to: 8 });
  assert.deepEqual(pullEnd(s, "to", 1, 10), { from: 2, to: 2.5 });
  assert.deepEqual(pullEnd(s, "to", 99, 10), { from: 2, to: 10 });
  assert.deepEqual([tenths(0), tenths(64.46), tenths(59.96)], ["0:00.0", "1:04.5", "1:00.0"]);
});
test("a post says what YouTube takes", () => {
  assert.equal(titleFor("Big <win> (edited) (2)"), "Big win");
  assert.equal([...titleFor("😀".repeat(120))].length, 100);
  assert.ok(postWrong(" ", "") && postWrong("a".repeat(101), "") && postWrong("a", "x > y") && !postWrong("ã".repeat(100), "b"));
});
test("an edited clip with no title of its own says so", () => {
  assert.equal(clipName({ game: "Tiny Game", name: "Tiny Game 2026-11-30 20-00-00 (edited)" }), "Tiny Game (edited)");
  assert.equal(clipName({ game: "Tiny Game", name: "big win (edited) (2)" }), "big win (edited) (2)");
  assert.equal(clipName({ game: "Tiny Game", name: "Tiny Game 2026-11-30 20-00-00" }), "Tiny Game");
});
