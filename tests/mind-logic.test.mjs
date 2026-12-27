// Run: npm test.
process.env.TZ = "Europe/London";

import { test } from "node:test";
import assert from "node:assert/strict";
import { marks, pastOf, placeOf, prompt, PROMPTS, resetWhen, wordsInMonth, sundayOf } from "../src/lib/mind/mind-logic.ts";

test("words this month", () => {
  const p = [{ date: "2026-12-18", words: 10 }, { date: "2026-12-01", words: 5 }, { date: "2026-11-30", words: 99 }, { date: "2027-12-02", words: 7 }];
  assert.equal(wordsInMonth(p, "2026-12-19"), 15);
});

test("prompt follows the weekday", () => {
  assert.notEqual(prompt("2026-12-19"), prompt("2026-12-20"));
  assert.equal(prompt("2026-12-19"), prompt("2026-12-26"));
  assert.equal(new Set([0, 1, 2, 3, 4, 5, 6].map((n) => prompt("2026-12-19", n))).size, 7); // each press asks another one
  assert.equal(prompt("2026-12-19", 7), prompt("2026-12-19"));
});

test("the Journal asks about today only", () => {
  for (const q of PROMPTS) { assert.match(q, /\btoday\b/, q); assert.doesNotMatch(q, /week|month|year/, q); }
});

test("the words looked for are marked, whatever signs are in them", () => {
  assert.deepEqual(marks("Rain, then tea.", "TEA rain"), ["", "Rain", ", then ", "tea", "."]);
  assert.deepEqual(marks("a (b) c", "(b)"), ["a ", "(b)", " c"]);
  assert.deepEqual(marks("a b", " "), ["a b"]);
});

test("a step of the reset opens the page it is about", () => {
  const to = (s) => placeOf(s)?.href;
  assert.equal(to("Look at next week in the calendar"), "/calendar/week");
  assert.equal(to("Check the food and write the grocery list"), "/shopping/?album=Groceries");
  assert.equal(to("Look at money: bills and spending"), "/money");
  assert.equal(to("Move loose notes where they belong"), "/notes");
  assert.equal(to("Tidy for 15 minutes"), "/wellbeing/cleaning");
  assert.equal(to("Water the plants"), undefined);
});

test("the reset says when it is, and never that it is late", () => {
  assert.match(resetWhen("2026-12-27", "2026-12-23"), /in 4 days, and you can start now/);
  assert.match(resetWhen("2026-12-27", "2026-12-26"), /tomorrow/);
  assert.match(resetWhen("2026-12-27", "2026-12-27"), /That is today/);
  assert.equal(resetWhen("2026-12-20", "2026-12-23"), "");
});

test("sunday of the week", () => {
  assert.equal(sundayOf("2026-12-19"), "2026-12-20");
  assert.equal(sundayOf("2026-12-20"), "2026-12-20");
  assert.equal(sundayOf("2026-12-21"), "2026-12-27");
});

test("a saved day goes into the list as the app would read it back", () => {
  assert.deepEqual(pastOf("2026-12-23", { text: "\n  First line \nand more", grateful: ["", "", ""] }), [{ date: "2026-12-23", first: "First line", words: 4 }]);
  assert.deepEqual(pastOf("2026-12-23", { text: " ", grateful: ["", "Sam", ""] }), [{ date: "2026-12-23", first: "", words: 0 }]);
  assert.deepEqual(pastOf("2026-12-23", { text: " \n", grateful: ["", " ", ""] }), []);
});
