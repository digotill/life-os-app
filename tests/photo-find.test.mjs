import { test } from "node:test";
import assert from "node:assert/strict";
import { findsAll, sift, whens } from "../src/lib/media/find-logic.ts";

const MONTHS = ["January", "March", "May", "October", "December"];

test("months, years and people are taken out, the rest is for the finder", () => {
  assert.deepEqual(sift("Ana snow 2024", ["Ana Maria"], MONTHS), { known: ["ana", "2024"], rest: "snow" });
  assert.deepEqual(sift("octo red car", [], MONTHS), { known: ["octo"], rest: "red car" });
  assert.deepEqual(sift("  ", ["Ana"], MONTHS), { known: [], rest: "" });
  assert.deepEqual(sift("photos of Ana and snow in December", ["Ana"], MONTHS), { known: ["ana", "december"], rest: "snow" }, "small words are no thing");
  assert.equal(sift("a dog on the beach", [], MONTHS).rest, "dog on the beach");
});

test("a photo is found by its words, or by what is in it, and always by the person too", () => {
  const list = ["a", "b", "c", "d"].map((key) => ({ key })), says = ["december 2024 ana", "december 2024 leo", "may 2023 snowman", "may 2023 ana"];
  const find = (known, rest, keys, sure = keys.length) => { const f = findsAll(list, says, known, rest, { keys, sure }); return [f.hits, f.near].map((l) => l.map((c) => c.key).join("")).join("|"); };
  assert.equal(find(["ana"], "snow", ["a", "b"]), "a|");
  assert.equal(find([], "snow", ["b", "a"]), "ba|c", "the best first; a part of a word comes after");
  assert.equal(find([], "snow", ["b", "a", "d"], 1), "b|adc", "what comes close stands apart");
  assert.equal(find([], "snow", []), "c|");
  assert.equal(find(["ana"], "", []), "ad|", "in the order of the wall");
  assert.equal(find([], "leo snow", ["a", "b"]), "ba|", "its own words help");
  assert.equal(find([], "snowman", ["a", "c"]), "ca|", "its name says it");
});

test("when: the last months, then the years before this one", () => {
  assert.deepEqual(whens(["2026-12", "2026-12", "2026-10", "2026-07", "2026-01", "2025-12", "2019-03", ""], (m) => m.slice(5), 2026), ["12", "10", "07", "2025", "2019"]);
});
