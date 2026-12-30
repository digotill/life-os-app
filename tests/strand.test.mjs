import test from "node:test";
import assert from "node:assert/strict";
import { BOW, HIGH, MOST, bead, bows, nearest, strand, wordOf } from "../src/lib/overview/strand.ts";

const days = Array.from({ length: 21 }, (_, i) => `2026-03-${String(i + 1).padStart(2, "0")}`);
const count = (d) => d.split("M").length - 1;

test("a bead for each day done, a ring for each day without, and nothing before the habit began", () => {
  const s = strand(days, (d) => d === "2026-03-08" || d === "2026-03-10", "2026-03-08");
  assert.equal(count(s.beads), 2);
  assert.equal(count(s.rings), 12, "14 days since it began, two of them done");
  const paid = strand(days, (d) => d === "2026-03-08", "2026-03-08", new Set(["2026-03-09"]));
  assert.deepEqual([count(paid.beads), count(paid.paid), count(paid.rings)], [1, 1, 12], "a spare day has a small bead and no ring");
  const none = strand(days, () => false, "");
  assert.equal(count(none.beads) + count(none.rings), 0);
  assert.equal(none.thread.match(/q15 5 30 0/g).length, 3, "a habit that has not begun: a thread with no weight on it");
  assert.equal(s.thread.match(/q15 5 30 0/g).length, 1);
});

test("the mouse finds the bead it is on, for each day of the thread", () => {
  for (let i = 0; i < days.length; i++) assert.equal(nearest(...bead(i), days.length), i);
  assert.equal(nearest(-50, 0, days.length), 0);
  assert.ok(nearest(9999, 20, days.length) < days.length, "past the end of the thread");
  for (let i = 0; i < days.length; i++) { const [x, y] = bead(i); assert.ok(x > 0 && x < 3 * BOW && y > 0 && y < HIGH); }
});

test("two beads never touch, also over the pin between two weeks", () => {
  for (let i = 0; i < 20; i++) { const [a, b] = [bead(i), bead(i + 1)]; assert.ok(Math.hypot(a[0] - b[0], a[1] - b[1]) > 8.8, `${i}`); }
});

test("as many weeks as fit, 26 with the large ones", () => {
  assert.equal(bows(690) + 1, 26);
  assert.equal(bows(2000), MOST);
  assert.equal(bows(300), 10);
  assert.equal(bows(0), 1);
});

test("one word for the strength, and no word of blame", () => {
  assert.equal(wordOf([]), "new");
  assert.equal(wordOf(Array(13).fill(80)), "new");
  assert.equal(wordOf(Array(40).fill(59)), "coming");
  assert.equal(wordOf(Array(40).fill(60)), "strong");
});
