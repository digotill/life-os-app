import test from "node:test";
import assert from "node:assert/strict";
import { LAPS, built, goesRound, near0, placeFor } from "../src/lib/media/round-logic.ts";

test("a row goes round only when no cover would stand in the window twice", () => {
  assert.equal(goesRound(24, 194, 1200), true);
  assert.equal(goesRound(6, 194, 1200), false);
  assert.equal(goesRound(24, 194, 0), false, "its width is not known yet");
  for (const n of [7, 8, 24]) if (goesRound(n, 194, 1200)) assert.ok(n * 194 - 16 >= 1200, `${n}`);
});

test("only the places near the window are built, however far it went", () => {
  const n = 24, step = 194, width = 1200;
  assert.deepEqual(built(0, width, step, n), [0, 14]);
  assert.deepEqual(built(0, width, step, 8), [0, 8], "no cover twice before it moves");
  for (const x of [2, 500, n * step - 10, n * step * 7 + 33]) {
    const [a, b] = built(x, width, step, n);
    assert.ok(a * step <= Math.max(0, x - width) + step && b * step >= x + 2 * width, `${x}`);
    assert.ok(b - a <= 22, `${b - a} covers`);
  }
  assert.equal(built(1e9, width, step, n)[1], n * LAPS);
});

test("keys go round too, and Home and End stay in the round", () => {
  assert.equal(placeFor("ArrowRight", 23, 24), 24);
  assert.equal(placeFor("ArrowLeft", 0, 24), 0);
  assert.equal(placeFor("Home", 30, 24), 24);
  assert.equal(placeFor("End", 30, 24), 47);
  assert.equal(placeFor("a", 30, 24), undefined);
  assert.equal(near0(24 * 194 * 3 + 50, 194, 24), 50);
});
