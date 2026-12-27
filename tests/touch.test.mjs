import { test } from "node:test";
import assert from "node:assert/strict";
import { onBack } from "../src/lib/ui/back.ts";
import { atEdge } from "../src/lib/ui/touch.ts";

test("Back runs close, and closing another way takes the watcher off", () => {
  const made = [];
  globalThis.CloseWatcher = class { gone = false; constructor() { made.push(this); } destroy() { this.gone = true; } };
  let closed = 0;
  const off = onBack(() => closed++);
  made[0].onclose();
  off();
  assert.deepEqual([closed, made[0].gone], [1, true]);
  delete globalThis.CloseWatcher;
  onBack(() => {})(); // no CloseWatcher: nothing to do, nothing thrown
});

test("Back asks again after a close that failed, until the thing is closed", async () => {
  const made = [];
  globalThis.CloseWatcher = class { constructor() { made.push(this); } destroy() { this.gone = true; } };
  let saved = false;
  const off = onBack(async () => saved);
  await made[0].onclose();
  assert.equal(made.length, 2); // the first one is used up
  saved = true;
  await made[1].onclose();
  assert.equal(made.length, 2);
  off();
  assert.equal(made[1].gone, true);
  // Closed while the save still ran: nothing is left behind.
  const stop = onBack(async () => false), last = made.at(-1).onclose();
  stop();
  await last;
  assert.equal(made.length, 3);
  delete globalThis.CloseWatcher;
});

test("the edges belong to Android's Back", () => {
  assert.equal(atEdge(5, 412), true);
  assert.equal(atEdge(400, 412), true);
  assert.equal(atEdge(200, 412), false);
});
