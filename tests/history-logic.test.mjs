// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { again, rowOf, shown, summary, tally, keyRating, arrow } from "../src/lib/media/history-logic.ts";

const e = (line, title, rating, date, o = {}) => ({ line, raw: "", title, tag: "", rating, date, note: "", ...o });
const all = [e(1, "Heat", 5, "2026-11-30"), e(2, "arrival", 4, "2026-10-01", { note: "slow" }), e(3, "Dune", 0, null), e(4, "Andor", 4, "2026-12-01", { tag: "series" })];

test("sorts by date, rating and title", () => {
  assert.deepEqual(shown(all, "", "any", "new").map((x) => x.title), ["Andor", "Heat", "arrival", "Dune"]);
  assert.deepEqual(shown(all, "", "any", "top").map((x) => x.title), ["Heat", "Andor", "arrival", "Dune"]);
  assert.deepEqual(shown(all, "", "any", "title").map((x) => x.title), ["Andor", "arrival", "Dune", "Heat"]);
});

test("filters by stars and search", () => {
  assert.deepEqual(shown(all, "", "4", "new").map((x) => x.title), ["Andor", "arrival"]);
  assert.deepEqual(shown(all, "", "none", "new").map((x) => x.title), ["Dune"]);
  assert.deepEqual(shown(all, "SLOW", "any", "new").map((x) => x.title), ["arrival"]);
  assert.deepEqual(shown([e(1, "Amélie", 5, null), e(2, "Ame", 5, null)], "amelie", "any", "new").map((x) => x.title), ["Amélie"]);
  assert.equal(shown([e(1, "Amelie", 5, null)], "Amélie", "any", "new").length, 1);
  assert.deepEqual(shown(all, "series", "any", "new").map((x) => x.title), ["Andor"]);
});

test("the row in the form is found again", () => {
  const heat = { ...all[0], raw: "- Heat" }, moved = { ...heat, line: 9 }, stars = { ...heat, raw: "- Heat · ★2", rating: 2 };
  assert.equal(again(heat, [all[1], moved]), moved);
  assert.equal(again(heat, [stars]), stars);
  assert.equal(again(heat, [all[1]]), heat);
});

test("counts and average", () => {
  assert.deepEqual(summary(all), { count: 4, rated: 3, avg: 4.3 });
  assert.deepEqual(summary([]), { count: 0, rated: 0, avg: 0 });
  assert.deepEqual(tally(all), [1, 0, 0, 0, 2, 1]);
});

test("keys set the rating", () => {
  assert.equal(keyRating("3"), 3);
  assert.equal(keyRating("0"), 0);
  assert.equal(keyRating("6"), null);
  assert.equal(arrow(0, "ArrowRight"), 1);
  assert.equal(arrow(5, "ArrowRight"), 5);
  assert.equal(arrow(3, "ArrowLeft"), 2);
  assert.equal(arrow(1, "ArrowDown"), 1);
  assert.equal(arrow(2, "a"), null);
});

test("the stars go to the title of this kind: a film and a series can have one name", () => {
  const list = [e(1, "Dune", 5, null, { tag: "movie" }), e(2, "dune", 0, null, { tag: "series" }), e(3, "Mushishi", 4, null, { tag: "series" }), e(4, "Celeste", 5, null)];
  const at = (title, tag) => rowOf(list, title, tag)?.line;
  assert.deepEqual([at("Dune", "movie"), at("Dune", "show"), at("DUNE", "series"), at("Dune")], [1, 2, 2, 2]);
  assert.equal(at("Mushishi", "anime"), 3, "what one calls a series, another calls anime");
  assert.equal(at("Mushishi", "movie"), undefined);
  assert.equal(at("Celeste"), 4);
});
