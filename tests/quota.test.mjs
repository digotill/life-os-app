import { test } from "node:test";
import assert from "node:assert/strict";
import { neverFull, newestOf } from "../src/lib/quota.ts";

/** A store that takes `room` letters. */
const small = (room) => {
  class Small {
    all = new Map();
    setItem(k, v) { const others = [...this.all].reduce((n, [key, x]) => n + (key === k ? 0 : x.length), 0); if (others + v.length > room) throw new Error("full"); this.all.set(k, v); }
    removeItem(k) { this.all.delete(k); }
  }
  neverFull(Small);
  return new Small();
};

test("a full store lets go of what is learned again, and keeps the rest", () => {
  const s = small(100);
  s.setItem("lifeos.photos.ratio", "x".repeat(80)); s.setItem("plan.reading", "1");
  s.setItem("nav.tabs", "y".repeat(40));
  assert.deepEqual([...s.all.keys()], ["plan.reading", "nav.tabs"]);
});

test("a write that never fits stops nothing, but a change of the phone says so", () => {
  const s = small(10);
  s.setItem("nav.tabs", "y".repeat(40));
  assert.equal(s.all.size, 0);
  assert.throws(() => s.setItem("life.queue", "y".repeat(40)), /full/);
});

test("the newest of a long map stay", () => {
  assert.deepEqual(newestOf({ a: 1, b: 2, c: 3 }, 2), { b: 2, c: 3 });
  const m = { a: 1 };
  assert.equal(newestOf(m, 2), m);
});
