// The day file with more than one writer (src/lib/day-save.ts): no tick and no line is lost, whoever wrote last.
import test from "node:test";
import assert from "node:assert/strict";
import { joinGoals, joinTop, Saver } from "../src/lib/day-save.ts";

const L = (words) => words.split(" ").filter(Boolean).map((w) => ({ text: w.replace("+", ""), done: w.endsWith("+") }));
const S = (lines) => lines.map((l) => l.text + (l.done ? "+" : "")).join(" ");
const top = (base, mine, theirs) => S(joinTop(L(base), L(mine), L(theirs)));

test("what was changed here goes into what the file holds now", () => {
  assert.equal(top("a b", "a+ b", "a b c"), "a+ b c", "the tick here and the line from the phone");
  assert.equal(top("a b", "a b", "a+ b"), "a+ b", "a tick from there stays");
  assert.equal(top("a+ b", "a b", "a+ b c"), "a b c", "a tick taken back here");
  assert.equal(top("a b", "a b c", "a b d"), "a b c d", "a new line on both");
  assert.equal(top("a b c", "a c", "a b c+"), "a c+", "deleted here");
  assert.equal(top("a b c", "a+ b c", "a c"), "a+ c", "deleted there");
  assert.equal(top("a b c", "c a b", "a b+ c"), "c a b+", "moved here");
  assert.equal(top("a b c", "a+ b c", "c b a"), "c b a+", "moved there");
  assert.equal(top("a b", "a x", "a b"), "a x", "new words");
  assert.equal(top("a b", "a x", "a y"), "a x y", "new words on both: both stay");
  assert.equal(top("a a", "a a+", "a a b"), "a a+ b", "the same words twice");
  assert.equal(top("", "a", "a+"), "a+", "added on both, done there");
});
test("goals count together", () => {
  const G = (done, target = 8, name = "Water") => ({ name, done, target });
  assert.deepEqual(joinGoals([G(2)], [G(3)], [G(4)]), [G(5)], "a glass here, two there");
  assert.deepEqual(joinGoals([G(2)], [G(1)], [G(2)]), [G(1)]);
  assert.deepEqual(joinGoals([G(7)], [G(8)], [G(8)]), [G(8)], "never over the target");
  assert.deepEqual(joinGoals([G(1)], [G(1, 6)], [G(3)]), [G(3, 6)], "a new target here");
  assert.deepEqual(joinGoals([], [G(0)], [G(2), G(1, 1, "Read")]), [G(2), G(1, 1, "Read")], "one that the file did not have when it was read");
  assert.deepEqual(joinGoals([G(1), G(1, 1, "Read")], [G(1)], [G(1), G(1, 1, "Read")]), [G(1)], "deleted here");
});

/** A file that refuses when it differs from what the page read, as write_day does. */
function disk(words) {
  const d = { day: { top: L(words), goals: [] }, down: false, writes: 0 };
  d.read = async () => structuredClone(d.day);
  d.write = async (_, day, was) => {
    if (d.down) throw "Could not write: another program uses the file.";
    if (JSON.stringify(was) !== JSON.stringify(d.day)) throw "Changed on disk. Reload to see it.";
    d.writes++;
    return structuredClone((d.day = structuredClone(day)));
  };
  return d;
}
const page = (words) => ({ top: L(words), goals: [] });

test("a tick on an old page keeps the line that the phone added", async () => {
  const d = disk("a b"), file = new Saver("2026-12-25", await d.read(), d);
  d.day.top.push(...L("phone"));
  const got = await file.save(page("a+ b"));
  assert.equal(S(d.day.top), "a+ b phone");
  assert.equal(S(got.top), "a+ b phone", "and the page gets it");
  // The page shows it, and he takes it out: it is not brought back.
  file.shows();
  await file.save(page("a+ b"));
  assert.equal(S(d.day.top), "a+ b");
});
test("a second tick before the page shows the first answer deletes nothing", async () => {
  const d = disk("a b"), file = new Saver("2026-12-25", await d.read(), d);
  d.day.top.push(...L("phone"));
  await file.save(page("a+ b"));
  await file.save(page("a+ b+")); // the page never showed "phone"
  assert.equal(S(d.day.top), "a+ b+ phone");
});
test("a save that failed is made up for by the next one", async () => {
  const d = disk("a b"), file = new Saver("2026-12-25", await d.read(), d);
  d.down = true;
  await assert.rejects(file.save(page("a+ b")).catch((e) => { throw new Error(e); }), /another program/);
  d.down = false;
  d.day.top.push(...L("phone"));
  await file.save(page("a+ b c"));
  assert.equal(S(d.day.top), "a+ b c phone");
});
test("a file that never holds still ends with an error and not in a circle", async () => {
  const d = disk("a"), file = new Saver("2026-12-25", await d.read(), { read: d.read, write: async () => { d.writes++; throw "Changed on disk. Reload to see it."; } });
  await assert.rejects(file.save(page("a+")).catch((e) => { throw new Error(e); }), /Changed on disk/);
  assert.equal(d.writes, 6);
});
