import { test } from "node:test";
import assert from "node:assert/strict";
import { findsAll, memories, sift, whens } from "../src/lib/media/find-logic.ts";

const MONTHS = ["January", "March", "May", "October", "December"];

test("months, years, people and albums are taken out, the rest is for the finder", () => {
  assert.deepEqual(sift("Ana snow 2024", ["Ana Maria", "Lisbon trip"], MONTHS), { known: ["ana", "2024"], rest: "snow" });
  assert.deepEqual(sift("octo red car", [], MONTHS), { known: ["octo"], rest: "red car" });
  assert.deepEqual(sift("  ", ["Ana"], MONTHS), { known: [], rest: "" });
});

test("a photo is found by its words, or by what is in it, and always by the person too", () => {
  const list = ["a", "b", "c", "d"].map((key) => ({ key })), says = ["december 2024 ana", "december 2024 leo", "may 2023 snowman", "may 2023 ana"];
  const find = (q, known, seen) => findsAll(list, says, q, known, new Set(seen)).map((c) => c.key).join("");
  assert.equal(find("ana snow", ["ana"], ["a", "b"]), "a");
  assert.equal(find("snow", [], ["a", "b"]), "abc");
  assert.equal(find("snow", [], []), "c");
  assert.equal(find("ana", ["ana"], []), "ad");
});

test("this week in other years: one a year, a sure day only, the starred one first, also over New Year", () => {
  const at = (y, m, d) => new Date(y, m - 1, d, 12).getTime(), p = (game, name, mtime) => ({ game, name, mtime });
  const list = [p("2026-12", "now", at(2026, 12, 27)), p("2025-12", "a", at(2025, 12, 25)), p("2025-12", "star", at(2025, 12, 28)), p("2024-12", "far", at(2024, 12, 5)),
    p("2023-12", "IMG_20231226_101500", at(2020, 1, 1)), p("2022-12", "copied", at(2026, 12, 27)), p("2019-12", "old", at(2019, 12, 30))];
  assert.deepEqual(memories(list, new Date(2026, 11, 27), (c) => c.name === "star").map((x) => [x.year, x.c.name]), [[2025, "star"], [2023, "IMG_20231226_101500"], [2019, "old"]]);
  assert.deepEqual(memories([p("2024-12", "eve", at(2024, 12, 31))], new Date(2027, 0, 2), () => false).map((x) => x.year), [2025]);
});

test("when: the last months, then the years before this one", () => {
  assert.deepEqual(whens(["2026-12", "2026-12", "2026-10", "2026-07", "2026-01", "2025-12", "2019-03", ""], (m) => m.slice(5), 2026), ["12", "10", "07", "2025", "2019"]);
});
