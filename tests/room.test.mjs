import { test } from "node:test";
import assert from "node:assert/strict";
import { aside, fits } from "../src/lib/ui/room.ts";

const keys = { gap: 8, high: 400, lid: 58, foot: 1020, up: true };

test("a panel opens where it wants to, and on the other side when the window ends there", () => {
  assert.equal(fits({ ...keys, at: { top: 980, bottom: 1008 } }).up, true); // the keys at the foot of a week
  assert.deepEqual(fits({ ...keys, at: { top: 300, bottom: 328 } }), { up: false, most: 684 }); // and under a list of one trip
  assert.equal(fits({ ...keys, up: false, at: { top: 900, bottom: 936 } }).up, true);
  assert.equal(fits({ ...keys, up: false, at: { top: 100, bottom: 136 } }).up, false);
});

test("a panel taller than both sides takes the larger one and scrolls inside", () => {
  assert.deepEqual(fits({ ...keys, foot: 512, lid: 118, at: { top: 447, bottom: 475 } }), { up: true, most: 321 });
  assert.deepEqual(fits({ ...keys, foot: 512, lid: 118, at: { top: 200, bottom: 230 } }), { up: false, most: 274 });
});

test("a panel moves sideways into the window", () => {
  assert.equal(aside(100, 300, 1000), 0);
  assert.equal(aside(900, 300, 1000), -208);
  assert.equal(aside(-40, 300, 1000), 48);
  assert.equal(aside(20, 300, 280), -12); // too wide: its beginning shows
});
