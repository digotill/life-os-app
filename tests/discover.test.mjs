// The words of Games > Discover (src/lib/discover/logic.ts). Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { about, cost, lead, rowName, runs, under, ways, when } from "../src/lib/discover/logic.ts";

const T = "2026-12-27", game = (more = {}) => ({ name: "Moss Harbor", why: "", date: "2026-12-20", about: "", soon: false, price: "£9.99", off: 0, until: "", free: false, percent: 91, reviews: 1200, ...more });

test("a day is said as one says it", () => {
  const at = (date, more) => when(game({ date, ...more }), T);
  assert.deepEqual([at(T), at("2026-12-28"), at("2026-12-26"), at("2027-01-14"), at("2027-10-27"), at("2020-09-17"), at(""), at("2027-03-31", { about: "March 2027" })],
    ["Today", "Tomorrow", "Yesterday", "14 January", "27 October 2027", "17 September 2020", "", "March 2027"]);
});

test("each row says why a game is in it", () => {
  assert.equal(under(game({ why: "like The Witcher 3" }), "like", T), "Like The Witcher 3");
  assert.equal(under(game({ why: "played 92731" }), "played", T), "93,000 people play it");
  assert.equal(under(game({ why: "free 2027-01-02" }), "cheap", T), "Free until 2 January");
  assert.equal(under(game({ off: 60, until: "2027-01-04" }), "cheap", T), "Until 4 January");
  assert.equal(under(game(), "kind", T), "91% like it");
  assert.equal(under(game({ reviews: 0 }), "kind", T), "");
  assert.deepEqual([about(8), about(4321), about(1366514)], ["8", "4,300", "1,367,000"]);
});

test("the large game says one thing about itself", () => {
  const say = (more) => lead(game(more), T);
  assert.equal(say({ why: "free 2027-01-02" }), "Free until 2 January");
  assert.deepEqual([say({ why: "like Hades" }), say(), say({ date: "2020-01-01" }), say({ date: "2020-01-01", off: 75, until: "2027-01-04" })], ["Like Hades", "New", "Much loved", "Cheaper until 4 January"]);
  assert.deepEqual([say({ soon: true, date: "2027-01-07" }), say({ soon: true, date: "2026-12-28" }), say({ soon: true, about: "March 2027" }), say({ soon: true, about: "2027" }), say({ soon: true, about: "No date yet", date: "" })],
    ["Coming 7 January", "Coming tomorrow", "Coming March 2027", "Coming 2027", "Coming, no date yet"]);
});

test("price, ways to play and the name of the row", () => {
  assert.deepEqual([cost(game()), cost(game({ free: true, price: "" })), cost(game({ why: "free 2027-01-02" })), cost(game({ price: "" }))], ["£9.99", "Free", "Free", ""]);
  assert.deepEqual([ways([2]), ways([1, 2]), ways([2, 9, 28]), ways([1]), ways([])], ["Alone", "Alone, with others", "Alone, together", "With others", ""]);
  assert.equal(runs({ mac: true, linux: false, deck: true }), "PC, Mac, Steam Deck");
  assert.deepEqual([rowName("cheap", { why: "free 2027-01-02" }).join(" "), rowName("cheap", { why: "" }).join(" "), rowName("soon").join(" ")], ["Free or half price", "Half price or less", "Coming soon"]);
});
