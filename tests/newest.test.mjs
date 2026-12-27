// Old answers and quick writes (src/lib/newest.ts): six presses of an arrow key are six moves, and a slow answer changes nothing back.
import test from "node:test";
import assert from "node:assert/strict";
import { newest, inLine } from "../src/lib/newest.ts";

const later = (ms, v) => new Promise((r) => setTimeout(() => r(v), ms));

test("only the answer that was asked for last counts", async () => {
  const ask = newest();
  let shown = "";
  const load = async (v, ms) => { const mine = ask(); const got = await later(ms, v); if (mine()) shown = got; };
  await Promise.all([load("monday", 30), load("tuesday", 5)]);
  assert.equal(shown, "tuesday");
});

test("writes go out in the order they were asked for, also after one that failed", async () => {
  const line = inLine(), done = [];
  const job = (name, ms) => async () => { await later(ms); if (name === "b") throw new Error("offline"); done.push(name); return name; };
  const all = await Promise.allSettled([line(job("a", 25)), line(job("b", 1)), line(job("c", 1))]);
  assert.deepEqual(done, ["a", "c"]);
  assert.deepEqual(all.map((r) => r.status), ["fulfilled", "rejected", "fulfilled"]);
});
