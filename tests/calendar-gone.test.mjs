// Which days of a repeat go, and what the Undo bar says (src/lib/calendar/repeat.ts). Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { counted, goes, goneWords } from "../src/lib/calendar/repeat.ts";

const day = (d, more = {}) => ({ id: `s_${d}`, start: `${d}T16:00:00`, all_day: false, recurring_id: "s", ...more });
const all = ["2026-12-11", "2026-12-18", "2026-12-25", "2027-01-01", "2027-01-08"].map((d) => day(d));
const other = [day("2026-12-25", { id: "x", recurring_id: "" }), day("2026-12-25", { id: "o_1", recurring_id: "o" })];
const left = (how, ev = all[2]) => [...all, ...other].filter((x) => !goes(x, ev, how)).map((x) => x.id);

test("one day, the rest, a stretch or all of a repeat go, and nothing else", () => {
  assert.equal(left("one").length, 6);
  assert.deepEqual(left("later"), ["s_2026-12-11", "s_2026-12-18", "x", "o_1"]);
  assert.deepEqual(left("all"), ["x", "o_1"]);
  assert.deepEqual(left(["2026-12-20", "2027-01-01"]), ["s_2026-12-11", "s_2026-12-18", "s_2027-01-08", "x", "o_1"], "both ends are out");
  assert.deepEqual(goes(day("2026-12-25", { start: "2026-12-25", all_day: true }), all[2], ["2026-12-25", "2026-12-25"]), true, "a whole day by its date");
});

test("the countdown ticket goes with the day it stands on, also when that day is in no list", () => {
  const ev = all[2], far = "s_20270305T160000Z", before = "s_20261204T160000Z";
  assert.deepEqual([far, before, "o_20270305T160000Z", ev.id].map((id) => counted(id, ev, "later")), [true, false, false, true]);
  assert.deepEqual([far, before].map((id) => counted(id, ev, "all")), [true, true]);
  assert.deepEqual([far, before].map((id) => counted(id, ev, "one")), [false, false]);
  assert.deepEqual([far, "s_20270310"].map((id) => counted(id, ev, ["2027-03-01", "2027-03-07"])), [true, false]);
});

test("an event that does not repeat goes alone, whatever is asked", () => {
  for (const how of ["one", "later", "all", ["2026-12-01", "2027-02-01"]]) assert.deepEqual(left(how, other[0]).includes("x"), false), assert.equal(left(how, other[0]).length, 6);
});

test("the bar says what went", () => {
  assert.deepEqual([goneWords("all", false), goneWords("one", true), goneWords("later", true), goneWords("all", true), goneWords(["a", "b"], true, 1), goneWords(["a", "b"], true, 4)],
    ["Deleted", "Deleted one day of", "Deleted the rest of", "Deleted all of", "Took 1 day out of", "Took 4 days out of"]);
});
