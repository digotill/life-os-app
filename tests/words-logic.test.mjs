// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dictionary, lastWords, linesOf } from "../src/lib/settings/words-logic.ts";

test("last dictation words lose punctuation and repeats", () => {
  assert.deepEqual(lastWords("i finished the report. then, the PR? amanhã"), ["i", "finished", "the", "report", "then", "PR", "amanhã"]);
  assert.deepEqual(lastWords("  "), []);
  assert.deepEqual(lastWords("CLAUDE.md /code-review"), ["CLAUDE.md", "code-review"]);
});

test("a corrected word is learned only after a yes", () => {
  const page = readFileSync(new URL("../src/lib/settings/Dictionary.svelte", import.meta.url), "utf8");
  assert.equal(page.match(/run\("dict_learn"/g).length, 1);
  assert.ok(/onclick=\{learn\}>Learn it</.test(page) && page.split("{learn}").length === 2 && !page.includes("learn();"));
});

test("the Dictionary has each word once, A to Z, and knows every line of it for Undo", () => {
  const w = {
    typing: [{ written: "because", line: "because = bc" }, { written: "Frieren", line: "Frieren = frirn" }],
    fixes: [{ written: "PZG", line: "PZG = pune x" }, { written: "PZG", line: "PZG = pzg" }, { written: "Frieren", line: "Frieren = free wren" }],
    spelling: ["Mochi", "Frieren"], prioritise: ["Frieren", "Erakantos"],
  };
  assert.deepEqual(dictionary(w), ["because", "Erakantos", "Frieren", "Mochi", "PZG"]);
  assert.deepEqual([dictionary(null), dictionary({}), linesOf(null, "x")], [[], [], []]);
  assert.deepEqual(linesOf(w, "Frieren"), [["typing", "Frieren = frirn"], ["words", "Frieren = free wren"], ["spelling", "Frieren"], ["prioritise", "Frieren"]]);
  assert.deepEqual(linesOf(w, "PZG").map((l) => l[1]), ["PZG = pune x", "PZG = pzg"]);
});
