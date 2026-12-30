import { test } from "node:test";
import assert from "node:assert/strict";
import { agoSays, otherYears, yearsAgo } from "../src/lib/life/years.ts";

const at = (d) => new Date(`${d}T12:00`).getTime(), pic = (d, name = d, ext = "jpg") => ({ name, game: d.slice(0, 7), mtime: at(d), path: `P/${name}.${ext}` });
const days = (l) => l.map((y) => [y.date, y.ago, y.words, y.photos.length]);

test("one day for each other year: this very day first, else the nearest one", () => {
  const got = otherYears([{ date: "2026-12-27" }, { date: "2024-12-26" }, { date: "2023-12-27" }, { date: "2022-12-20" }],
    [pic("2025-12-28"), pic("2025-12-27", "a"), pic("2025-12-27", "b"), pic("2024-12-27", "c"), pic("2023-12-27", "d"), pic("2021-12-27", "film", "mp4")], "2026-12-27");
  assert.deepEqual(days(got), [["2025-12-27", 1, false, 2], ["2024-12-27", 2, false, 1], ["2023-12-27", 3, true, 1]]);
});

test("two days as near: the one with words", () => {
  assert.deepEqual(days(otherYears([{ date: "2024-12-28" }], [pic("2024-12-26")], "2026-12-27")), [["2024-12-28", 2, true, 0]]);
});

test("a photo counts only when its day is sure, and New Year parts nothing", () => {
  assert.deepEqual(otherYears([], [{ ...pic("2024-12-27", "copied"), mtime: at("2026-12-27") }], "2026-12-27"), []);
  assert.deepEqual(days(otherYears([{ date: "2024-12-31" }], [], "2027-01-02")), [["2024-12-31", 2, true, 0]]);
  assert.deepEqual(days(otherYears([{ date: "2027-01-01" }], [], "2027-12-30")), [["2027-01-01", 1, true, 0]], "two days after this day a year ago");
  assert.deepEqual(otherYears([{ date: "2026-12-26" }], [], "2026-12-27"), [], "yesterday is not another year");
});

test("29 February has other years too", () => assert.deepEqual(days(otherYears([{ date: "2027-02-28" }], [], "2028-02-29")), [["2027-02-28", 1, true, 0]]));

test("how long ago", () => assert.deepEqual([1, 2, 10].map(agoSays), ["A year ago", "2 years ago", "10 years ago"]));
test("the open day says the same as its card", () => assert.deepEqual(["2025-12-27", "2025-12-24", "2025-03-01", "2026-12-26", "2026-06-27"].map((d) => yearsAgo(d, d === "2025-03-01" ? "2027-03-01" : "2026-12-27")),
  ["A year ago", "A year ago", "2 years ago", undefined, undefined], "two years with no 29 February in them are two"));
