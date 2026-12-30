// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { finder, keepSame, linesFor, marked, peek, plain, seats, wordsOf } from "../src/lib/mind/notes-logic.ts";

const note = (title, body) => ({ title, body });
const find = finder((n) => [n.title, n.body]);

test("words are found in any order, without accents, and a title comes first", () => {
  const a = note("House", "The boiler code is 4417"), b = note("Boiler", "Call Ana in S\u00e3o Jorge"), c = note("Trip", "tea");
  const all = [a, b, c];
  assert.deepEqual(find(all, wordsOf("boiler")), [b, a]);
  assert.deepEqual(find(all, wordsOf("  CODE boiler ")), [a]);
  assert.deepEqual(find(all, wordsOf("sao ana")), [b]);
  assert.deepEqual(find(all, wordsOf("house code")), [a], "one word in the title, one in the text");
  assert.deepEqual(find(all, wordsOf("zebra")), []);
  assert.equal(find(all, wordsOf("  ")), all, "no word: the very same list");
  for (const s of ["\u0130stanbul \u00c7a", "na\u00efve \ud83d\ude00 caf\u00e9", "\u1e9e\u00df"]) assert.equal(plain(s).length, s.length, s);
});

test("every word is marked at its own place", () => {
  const cut = (t, q) => marked(t, wordsOf(q)).map((p) => (p.hit ? `[${p.t}]` : p.t)).join("");
  assert.equal(cut("Caf\u00e9 and tea, tea and caf\u00e9", "tea cafe"), "[Caf\u00e9] and [tea], [tea] and [caf\u00e9]");
  assert.equal(cut("scarfs", "scar scarf"), "[scarf]s", "the longer word wins");
  assert.equal(cut("plain", "x"), "plain");
  assert.equal(cut("", "x"), "");
});

test("a tile shows the line with the word", () => {
  const body = `${"one line\n".repeat(30)}the key is under the mat\nlast`;
  assert.equal(peek(body), body.slice(0, 400));
  assert.equal(peek(body, ["key"]), "\u2026the key is under the mat\nlast");
  assert.ok(peek("the key\nmore", ["key"]).startsWith("the key"), "in view already");
  const long = `${"word ".repeat(200)}zebra end`;
  assert.match(peek(long, ["zebra"]), /^\u2026(word ){5,14}zebra end$/);
  assert.match(peek("x".repeat(900) + "zebra", ["zebra"]), /^\u2026x+zebra$/);
  assert.equal(peek("tea", ["title"]), "tea", "the word is in the title only");
});

test("a list shows what is open first, and what he looks for before that", () => {
  const items = ["a", "b", "c", "d", "e", "f"].map((text, i) => ({ text, done: i < 2 }));
  assert.deepEqual(linesFor(items), [2, 3, 4, 5, 0]);
  assert.deepEqual(linesFor(items, ["b"], 3), [1, 2, 3]);
  assert.deepEqual(linesFor([]), []);
});

test("a card has a fixed column, whatever its height, and none is lost", () => {
  const first = seats(null, ["a", "b", "c", "d", "e"], 3, true);
  assert.deepEqual(first.cols, [["a", "d"], ["b", "e"], ["c"]], "from left to right");
  assert.deepEqual(seats(first, ["e", "d", "c", "b", "a"], 3, true).cols, first.cols, "another order moves nothing while the page is open");
  assert.deepEqual(seats(first, ["a", "b", "c", "d", "e", "new"], 3, true).cols, [["a", "d"], ["b", "e"], ["new", "c"]], "a new one is on top");
  assert.deepEqual(seats(first, ["a", "b", "c", "d", "e", "new"], 3, false).cols, [["a", "d"], ["b", "e"], ["c", "new"]], "or at the end");
  assert.deepEqual(seats(first, ["a", "b", "c"], 2, true).cols, [["a", "c"], ["b"]], "another width deals anew");
  assert.deepEqual(seats(null, [], 2, true).cols, [[], []]);
  assert.equal(seats(null, Array.from({ length: 500 }, (_, i) => `${i}`), 4, true).cols.flat().length, 500);
});

test("each card goes to the column that is the shortest by then", () => {
  const high = { a: 300, b: 40, c: 100, d: 50, e: 200, new: 10 }, tall = (f) => high[f];
  const first = seats(null, ["a", "b", "c", "d", "e"], 3, true, tall);
  assert.deepEqual(first.cols, [["a"], ["b", "d", "e"], ["c"]]);
  assert.deepEqual(seats(first, ["new", "a", "b", "c", "d", "e"], 3, true, tall).cols, [["a"], ["b", "d", "e"], ["new", "c"]]);
});

test("a card that is pinned and unpinned goes back to its place", () => {
  const all = ["a", "b", "c", "d", "e", "f", "g"], first = seats(null, all, 3, true), left = seats(first, all.filter((f) => f !== "d"), 3, true);
  assert.deepEqual(left.cols, [["a", "g"], ["b", "e"], ["c", "f"]], "only its own column closes the gap");
  assert.deepEqual(seats(left, all, 3, true).cols, first.cols);
  const none = seats(seats(null, ["a"], 3, true), [], 3, true);
  assert.deepEqual(seats(none, ["a"], 3, true).cols, [["a"], [], []]);
});

test("what did not change stays the very same thing", () => {
  const id = (n) => n.title, same = (a, b) => a.body === b.body;
  const old = [note("a", "1"), note("b", "2")];
  assert.equal(keepSame(old, [note("a", "1"), note("b", "2")], id, same), old);
  const next = keepSame(old, [note("b", "3"), note("a", "1")], id, same);
  assert.equal(next[1], old[0]);
  assert.equal(next[0].body, "3");
  assert.equal(keepSame(old, [note("a", "1")], id, same).length, 1);
});
