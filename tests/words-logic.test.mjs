// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { lastWords, shownForms, spelled, split, matchWords, yourWords } from "../src/lib/settings/words-logic.ts";

test("last dictation words lose punctuation and repeats", () => {
  assert.deepEqual(lastWords("i finished the report. then, the PR? amanhã"), ["i", "finished", "the", "report", "then", "PR", "amanhã"]);
  assert.deepEqual(lastWords("  "), []);
  assert.deepEqual(lastWords("CLAUDE.md /code-review"), ["CLAUDE.md", "code-review"]);
});

test("more than one in a field: a comma or a bar between them", () => {
  assert.deepEqual(split("leovana| reovana |, tovana"), ["leovana", "reovana", "tovana"]);
  assert.deepEqual(split(" , |"), []);
  assert.deepEqual(shownForms(split("pzg|p z g|p\\.x\\.g\\.")), ["pzg"]); // pieces of letters are not shown
  assert.deepEqual(shownForms(["p z g"]), ["p z g"]); // but a word is never without what it has
});

test("letter-by-letter forms are spotted, words are not", () => {
  for (const f of ["p z g", "g l a", "p\\.r\\.", "p r"]) assert.equal(spelled(f), true, f);
  for (const f of ["pzg", "pull request", "pune x games", "erakantos", "pi ?ar", "a"]) assert.equal(spelled(f), false, f);
});

test("a corrected word is learned only after a yes", async () => {
  const { readFileSync } = await import("node:fs");
  const page = readFileSync(new URL("../src/lib/settings/YourWords.svelte", import.meta.url), "utf8");
  assert.equal(page.match(/run\("dict_learn"/g).length, 1);
  assert.ok(/onclick=\{learn\}>Learn it</.test(page) && page.split("{learn}").length === 2 && !page.includes("learn();"));
});

test("Your words is one list, A to Z, each word once with what he types and what is heard", () => {
  const all = yourWords({
    typing: [{ typed: "bc", written: "because" }, { typed: "frirn", written: "Frieren" }, { typed: "cuz", written: "because" }],
    fixes: [{ written: "PZG", heard: "pune x" }, { written: "PZG", heard: "pzg|pune x" }, { written: "Frieren", heard: "free wren" }],
    spelling: ["Mochi", "Frieren"], prioritise: ["Frieren", "Erakantos"],
  });
  assert.deepEqual(all.map((m) => [m.word, m.typed.join(), m.heard.join()]), [["because", "bc,cuz", ""], ["Erakantos", "", ""], ["Frieren", "frirn", "free wren"], ["Mochi", "", ""], ["PZG", "", "pune x,pzg"]]);
  assert.deepEqual([yourWords(null), yourWords({})], [[], []]);
  assert.deepEqual(["CUZ", "wren", " ", "zz"].map((q) => matchWords(all, q).length), [1, 1, 5, 0]);
});
