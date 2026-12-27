// The cards of a page: where they stand, which are off. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { cardsOf, columnsOf, put, step, turn, wordsOf } from "../src/lib/ui/cards-logic.ts";

const cards = [{ id: "a", label: "A" }, { id: "b", label: "B" }, { id: "c", label: "C", col: 1 }];
const two = (saved) => columnsOf(saved, cards, 2);

test("a card that is new stands last in its own column, one that is gone is dropped", () => {
  assert.deepEqual(wordsOf(two(undefined)), ["a", "b", "|", "c"]);
  assert.deepEqual(wordsOf(two(["-b", "gone", "|", "c", "c"])), ["-b", "a", "|", "c"]);
  assert.deepEqual(wordsOf(columnsOf(["c", "|", "a"], cards)), ["c", "a", "b"]); // one column reads a list of two
});
test("a card is put before another one, at the end, or stays", () => {
  assert.deepEqual(wordsOf(put(two(), "c", 0, "b")), ["a", "c", "b", "|"]);
  assert.deepEqual(wordsOf(put(two(), "a", 1)), ["b", "|", "c", "a"]);
  const c = two();
  assert.equal(put(c, "a", 0, "a"), c);
});
test("arrow keys go along the column and over to the other one", () => {
  assert.deepEqual(wordsOf(step(two(), "a", "ArrowDown")), ["b", "a", "|", "c"]);
  assert.deepEqual(wordsOf(step(two(), "b", "ArrowUp")), ["b", "a", "|", "c"]);
  assert.deepEqual(wordsOf(step(two(), "a", "ArrowRight")), ["b", "|", "a", "c"]);
  assert.deepEqual(wordsOf(step(two(), "a", "ArrowUp")), ["a", "b", "|", "c"]);
  assert.deepEqual(wordsOf(step(columnsOf(undefined, cards), "a", "ArrowRight")), ["b", "a", "c"]);
});
test("off and on again", () => assert.deepEqual(wordsOf(turn(two(), "a")), ["-a", "b", "|", "c"]));
test("the order and the hidden cards of before are read once more", () => {
  assert.deepEqual(cardsOf({ today_order: ["countdown", "habits"], today_hidden: ["habits"] }).overview, ["now", "things", "|", "did", "countdown", "-habits"]);
  assert.deepEqual(cardsOf({ cards: { overview: ["things"], money: [1, "x"], bad: 3 }, today_hidden: ["habits"] }), { overview: ["things"], money: ["x"] });
  assert.deepEqual(cardsOf({}), {});
});
