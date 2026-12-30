import { test } from "node:test";
import assert from "node:assert/strict";
import { DOWN, Swap, UP } from "../src/lib/soft.ts";

test("a change goes down first, then the next one starts, in about a second", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const did = [], s = new Swap();
  s.change(() => did.push("down"), () => did.push("next"));
  t.mock.timers.tick(DOWN - 1);
  assert.deepEqual([did, s.leaving], [["down"], true]);
  t.mock.timers.tick(1);
  assert.deepEqual([did, s.leaving], [["down", "next"], false]);
  assert.ok(DOWN + UP <= 1000);
});

test("ten quick presses take no longer than one, and only the last one starts", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const did = [], s = new Swap();
  for (let i = 0; i < 10; i++) { s.change(() => did.push("down"), () => did.push(i)); t.mock.timers.tick(30); }
  t.mock.timers.tick(DOWN - 300);
  assert.deepEqual(did, ["down", 9]);
});

test("after a cut nothing starts, and the next change works again", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const did = [], s = new Swap();
  s.change(() => {}, () => did.push("never"));
  s.cut();
  t.mock.timers.tick(2000);
  s.change(() => {}, () => did.push("yes"));
  t.mock.timers.tick(DOWN);
  assert.deepEqual([did, s.leaving], [["yes"], false]);
});
