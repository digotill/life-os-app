import test from "node:test";
import assert from "node:assert/strict";
import { Kept, slept } from "../src/lib/focus-kept.ts";

const s = (minutes) => ({ date: "2026-12-23", time: "10:00", minutes, what: "" });

test("minutes the file does not take wait, and go later in their order", async () => {
  const file = [], disk = [];
  let locked = true;
  const k = new Kept([s(5)], (l) => disk.push(l.map((x) => x.minutes)), async (x) => { if (locked) throw "locked"; file.push(x.minutes); });
  k.add(s(25));
  assert.equal(await k.flush(), "locked");
  assert.deepEqual([file, disk.at(-1), k.waiting], [[], [5, 25], 2]);
  locked = false;
  assert.equal(await k.flush(), "");
  assert.deepEqual([file, disk.at(-1), k.waiting], [[5, 25], [], 0]);
});

test("a window that may keep nothing still writes its minutes, and a session that ends meanwhile goes too", async () => {
  const file = [];
  const k = new Kept([], () => { throw "no storage"; }, async (x) => { await new Promise((r) => setTimeout(r, 2)); file.push(x.minutes); });
  k.add(s(15));
  const one = k.flush();
  k.add(s(45));
  await Promise.all([one, k.flush()]); // pressed twice: still each one once
  assert.deepEqual(file, [15, 45]);
});

test("a laptop that slept ends the session, a hidden window does not", () => {
  const at = Date.now();
  assert.ok(!slept(at, at + 90_000), "a hidden window looks once a minute");
  assert.ok(slept(at, at + 60 * 60_000));
  assert.ok(!slept(0, at), "nothing runs");
});
