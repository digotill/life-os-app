import { test } from "node:test";
import assert from "node:assert/strict";
import { fitted, linesOver, roomOver } from "../src/lib/calendar/over.ts";

test("a day's own things begin right under its names and bars, a day without any at the top", () => {
  // Christmas from Thursday to Saturday, two periods on Sunday, a bar on Friday.
  const at = linesOver([{ s: 3, e: 6, row: 0 }, { s: 6, e: 7, row: 0 }, { s: 6, e: 7, row: 1 }], [{ s: 4, e: 5 }], 7);
  assert.deepEqual(at, { rows: [1], from: [0, 0, 0, 1, 2, 1, 2], lines: 2 });
  assert.deepEqual(linesOver([], [], 2), { rows: [], from: [0, 0], lines: 0 });
});

test("bars never lie over each other or over a name", () => {
  const { rows, from } = linesOver([{ s: 0, e: 2, row: 0 }], [{ s: 1, e: 4 }, { s: 3, e: 5 }, { s: 5, e: 6 }], 7);
  assert.deepEqual(rows, [1, 2, 0]);
  assert.deepEqual(from, [1, 2, 2, 3, 3, 1, 0]);
});

test("a week that is mostly empty there shows two things a day, a full one four, a low window less, never none", () => {
  assert.deepEqual(roomOver([0, 1, 0, 0, 2, 1, 5], [0, 0, 0, 1, 2, 1, 2], 7), [2, 2, 2, 2, 2, 2, 2]);
  assert.deepEqual(roomOver([3, 2, 4, 2, 2, 1, 5], [0, 0, 0, 1, 2, 1, 2], 7), [4, 4, 4, 4, 4, 4, 4]);
  assert.deepEqual(roomOver([3, 2, 4, 2, 2, 1, 5], [0, 0, 0, 1, 2, 1, 4], 4), [4, 4, 4, 3, 2, 3, 1]);
});

test("ten bars on one day leave room for the hours, and each day knows how many are left out", () => {
  const ten = Array.from({ length: 10 }, () => ({ s: 2, e: 3 })), long = { s: 1, e: 5 };
  const got = fitted([{ s: 0, e: 7, row: 0 }], [long, ...ten], 7, 5);
  assert.equal(got.bars.length, 4);
  assert.deepEqual(got.out, [0, 0, 7, 0, 0, 0, 0]);
  assert.deepEqual(fitted([], [long], 7, 0), { bars: [long], out: [0, 0, 0, 0, 0, 0, 0] });
});
