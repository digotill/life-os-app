import { test } from "node:test";
import assert from "node:assert/strict";
import { drop } from "../src/lib/shell/ink.ts";

const a = { at: 10, size: 60 }, b = { at: 310, size: 90 };

test("the drop starts on the old tab and ends on the new one, both ways", () => {
  for (const [from, to] of [[a, b], [b, a]]) {
    assert.deepEqual(drop(from, to, 0), from);
    const end = drop(from, to, 1);
    assert.ok(Math.abs(end.at - to.at) < 0.01 && Math.abs(end.size - to.size) < 0.01);
  }
});

test("on its way it is longer than at rest and never leaves the two tabs", () => {
  for (const [from, to] of [[a, b], [b, a]]) for (let i = 1; i < 10; i++) {
    const d = drop(from, to, i / 10);
    assert.ok(d.at >= 10 - 0.01 && d.at + d.size <= 400.01 && d.size > 59);
  }
  assert.ok(drop(a, b, 0.1).size > 120);
});

test("a long way does not make it a long bar", () => {
  for (let i = 0; i <= 20; i++) assert.ok(drop(a, { at: 2000, size: 60 }, i / 20).size <= 96.01);
});
