// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { inOrder } from "../src/lib/home/order.ts";

test("writes keep their order, and the files are read once at the end", async () => {
  const log = [];
  const run = inOrder(() => log.push("read"), (m) => log.push(m));
  const slow = (n, ms) => () => new Promise((r) => setTimeout(() => { log.push(n); r(); }, ms));
  const all = await Promise.all([run(slow("a", 20)), run(slow("b", 1)), run(slow("c", 5))]);
  assert.deepEqual([log, all], [["a", "b", "c", "read"], [true, true, true]]);
});

test("a write that fails says so after the read, and the next one still runs", async () => {
  const log = [];
  const run = inOrder(() => log.push("read"), (m) => log.push(m));
  const all = await Promise.all([run(async () => { throw "no"; }), run(async () => log.push("b"))]);
  assert.deepEqual([log, all], [["read", "no", "b", "read"], [false, true]]);
});
