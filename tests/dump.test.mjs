import { test } from "node:test";
import assert from "node:assert/strict";
import { beganAt, clockOf, countWords, firstWords, withSaid } from "../src/lib/mind/dump-logic.ts";
import { asValue, clear, fieldsOf, known, placeOf } from "../src/lib/mind/steps-logic.ts";

test("spoken words go under what stands there and change none of it", () => {
  assert.equal(withSaid("", "One.", true), "One.");
  assert.equal(withSaid("typed", "One.", false), "typed One.");
  assert.equal(withSaid("typed", "One.", true), "typed\nOne.", "a long pause begins a line");
  assert.equal(withSaid("- a\n", "One.", true), "- a\nOne.", "never an empty line of ours");
  assert.equal(withSaid("typed ", "", true), "typed ");
  assert.equal(withSaid("two  ", "One.", false), "two  One.");
});

test("the time of a talk, its words and its first line", () => {
  assert.deepEqual([0, 75, 3599, 3725].map(clockOf), ["0:00", "1:15", "59:59", "1:02:05"]);
  assert.equal(beganAt("1800000000-812-0"), 1800000000000);
  assert.deepEqual([countWords(" a  b\nc "), countWords(""), firstWords("\n  \n Hi there\nx"), firstWords("")], [3, 0, "Hi there", ""]);
});
test("a sentence that begins gets its capital, a word in the middle does not", () => {
  assert.equal(withSaid("One.", "after that", false), "One. After that");
  assert.equal(withSaid("and then", "after that", false), "and then after that");
  assert.equal(withSaid("One", "after that", true), "One\nAfter that");
  assert.equal(withSaid("One.", "iPhone", false), "One. iPhone");
});
test("a step asks what is open, shows what is known, and says where it goes", () => {
  const s = { text: "See Ana", said: "", tool: "add_event", args: { title: "See Ana", date: "2027-01-08" }, need: ["title", "date"], card: "", out: false, ask: [{ key: "time", ask: "What time?", choices: ["7 pm", "whenever", "20:00"] }] };
  assert.deepEqual(fieldsOf(s).map((f) => [f.key, f.kind, f.asked, f.choices.join()]), [["time", "time", true, "19:00,20:00"], ["date", "day", false, ""]]);
  assert.deepEqual([placeOf(s), placeOf(s, { date: "" })], ["Calendar", "To-do"], "without its day it is a to-do");
  assert.deepEqual([asValue("time", "7 pm"), asValue("time", "6"), asValue("time", "soon"), asValue("time", " "), asValue("day", "2027-01-08"), asValue("day", "Friday")], ["19:00", "18:00", null, "", "2027-01-08", null]);
  assert.deepEqual([clear(s), clear({ ...s, ask: [] }), clear({ ...s, ask: [], tool: "ask_jarvis" })], [false, true, false]);
  assert.equal(known({ ...s, args: { items: ["milk", "eggs"] } }, "items"), "milk, eggs");
});
