// How fast a page moves decides what it loads (src/lib/ui/travel-logic.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { Late, REST, Way, turns } from "../src/lib/ui/travel-logic.ts";

/** Scrolls `px` per frame of 16 ms, on a screen of 800 px. */
const pull = (px, frames = 20) => { const w = new Way(); let t = 1000; for (let i = 1; i <= frames; i++) w.moved(0, i * px, (t += 16), 1200, 800); return { w, t }; };

test("the pace: slow, middle, fast, and still a moment after the last move", () => {
  assert.equal(new Way().pace(0), "still");
  for (const [px, pace] of [[10, "slow"], [50, "middle"], [200, "fast"]]) { const { w, t } = pull(px); assert.equal(w.pace(t), pace, `${px} px a frame`); }
  const { w, t } = pull(200);
  assert.equal(w.pace(t + REST - 1), "fast");
  assert.equal(w.pace(t + REST), "still");
});

test("a jump out of rest is fast, a single notch of the wheel is not", () => {
  const jump = new Way(), notch = new Way();
  jump.moved(0, 90_000, 5000, 1200, 800);
  notch.moved(0, 30, 5000, 1200, 800);
  assert.equal(jump.pace(5000), "fast");
  assert.equal(notch.pace(5000), "slow");
});

test("the way is known, up and down and to the side", () => {
  const w = new Way(0, 500);
  w.moved(0, 400, 1000, 1200, 800); assert.equal(w.way, -1);
  w.moved(0, 450, 1016, 1200, 800); assert.equal(w.way, 1);
  w.moved(90, 450, 1032, 1200, 800); assert.equal(w.way, 1);
});

test("the middle of the screen goes first, then what comes, and what lies behind is left out", () => {
  const at = (top) => ({ top, bottom: top + 10 }), list = [at(-40), at(0), at(45), at(80), at(140), at(110)];
  assert.deepEqual(turns(list, 0, 100, 1), [2, 3, 1, 5, 4]);
  assert.deepEqual(turns(list, 0, 100, -1), [2, 3, 1, 0]);
  assert.equal(turns(list, 0, 100, 0).length, 6, "never moved: both sides");
});

test("tiles that a scroll brings wait as boxes: none while it flies, a few per frame after", () => {
  const late = new Late(), row = (i) => ({ key: `k${i}`, top: i * 100, bottom: i * 100 + 90 }), some = (a, b) => Array.from({ length: b - a }, (_, i) => row(a + i));
  late.all(["k0", "k1", "k2"]);
  assert.equal(late.look(some(1, 6), 100, 400, 1, "fast", 2), false, "nothing to do until it is slower");
  assert.deepEqual([...late.plain], ["k3", "k4", "k5"], "what stood there stays");
  assert.equal(late.look(some(1, 6), 100, 400, 1, "slow", 2), true);
  assert.deepEqual([...late.plain], ["k5"], "on the screen first, then the next one on the way");
  late.look(some(1, 6), 100, 400, 1, "slow", 2);
  assert.equal(late.plain.size, 0);
  late.look(some(20, 24), 2000, 2300, 1, "fast", 2);
  assert.equal(late.plain.size, 4);
  late.all(["k20"]);
  assert.equal(late.plain.size, 0, "a jump by a key builds all of it");
});

test("what lies behind gets its turn at rest, and only then", () => {
  const late = new Late(), behind = { key: "b", top: -200, bottom: -110 };
  late.all([]);
  late.look([behind], 0, 800, 1, "slow", 4);
  assert.equal(late.plain.size, 1);
  late.look([behind], 0, 800, 1, "still", 4);
  assert.equal(late.plain.size, 0);
});
