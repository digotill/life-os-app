// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { byAisle, atHome, clock, inBook, minutesOf, missing, needText, saidOf, sameKey, stillHome, thing, timesIn, usualShop } from "../src/lib/wellbeing/meals-logic.ts";
import fs from "node:fs";
import { stayAwake } from "../src/lib/wellbeing/awake.ts";

test("groceries group by aisle in shop order, hand-made aisles last", () => {
  const g = byAisle([
    { aisle: "Pantry", text: "Rice", done: false },
    { aisle: "Produce", text: "Lemons", done: true },
    { aisle: "Pet", text: "Food", done: false },
    { aisle: "produce", text: "Apples", done: false },
  ]);
  assert.deepEqual(g.map((x) => x.aisle), ["Produce", "Pantry", "Pet"]);
  assert.equal(g[0].items.length, 2);
});

test("hand-made aisles that differ only in capitals are one", () => {
  const g = byAisle([{ aisle: "Pet", text: "Food", done: false }, { aisle: "pet", text: "Sand", done: true }]);
  assert.deepEqual(g.map((x) => [x.aisle, x.items.length]), [["Pet", 2]]);
  assert.deepEqual(byAisle([]), []);
});

const got = (aisle, text, done = false) => ({ aisle, text, done });
const dish = (name, ...things) => ({ name, ingredients: things.map((text) => ({ text, aisle: "Other" })) });

test("a thing is the same with another amount, but butter is no peanut butter", () => {
  assert.deepEqual(["200 g flour, sifted", "2 eggs", "1/2 tsp salt", "a pinch of salt", "Lemons", "1 tin of beans", "500g pasta", "2 x 400 g tins tomatoes", "7up", "Grapes"].map(thing),
    ["flour", "eggs", "salt", "salt", "Lemons", "beans", "pasta", "tomatoes", "7up", "Grapes"]);
  for (const [a, b] of [["2 Eggs", "egg"], ["Tomatoes", "1 large tomato"], ["berries", "Berry"], ["Crème fraîche", "creme fraiche"], ["Glasses", "glass"]]) assert.equal(sameKey(a), sameKey(b), a);
  assert.notEqual(sameKey("Butter"), sameKey("Peanut butter"));
  assert.equal(sameKey("Hummus"), "hummus");
});

test("one list of names for this page and wellbeing.rs", () => {
  for (const [a, b] of fs.readFileSync(new URL("fixtures/things.txt", import.meta.url), "utf8").trim().split(/\r?\n/).map((l) => l.split(" = "))) assert.equal(sameKey(a), sameKey(b), `${a} and ${b}`);
  assert.notEqual(sameKey("cloves"), sameKey("garlic"));
});

test("the recipe book: favourites first, then the order he picked, and a search in all of it", () => {
  const kitchen = [got("Cupboard", "Rice"), got("Dinner", "Eggs"), got("Cupboard", "Milk", true), got("Lunch", "Tomato soup"), got("My notes", "Beans")];
  const own = (d, time, mtime, star = false, tags = []) => ({ ...d, time, mtime, star, tags });
  const all = [own(dish("Toast"), 5, 9), own(dish("Chilli", "Beans", "100 g rice", "Peppers", "Onions"), 45, 3, true, ["batch"]), own(dish("Pancakes", "2 eggs", "Milk"), 20, 7), own(dish("Tomato soup", "Tomatoes"), null, 5), own(dish("Egg rice", "1 egg", "Rice", "Water"), 15, 1)];
  const names = (by, q) => inBook(all, kitchen, by, q).map((c) => c.recipe.name).join();
  assert.equal(names("name"), "Chilli,Egg rice,Pancakes,Toast,Tomato soup");
  assert.equal(names("time"), "Chilli,Toast,Egg rice,Pancakes,Tomato soup");
  assert.equal(names("new"), "Chilli,Toast,Pancakes,Tomato soup,Egg rice");
  assert.deepEqual(inBook(all, kitchen, "home").map((c) => `${c.recipe.name}: ${needText(c.recipe, c.needs)}`), ["Chilli: Buy 3 things", "Egg rice: You have it all", "Tomato soup: You have it all", "Pancakes: Buy milk", "Toast: "]);
  assert.deepEqual([names("name", "egg"), names("name", "BATCH onion"), names("name", "zebra")], ["Egg rice,Pancakes", "Chilli", ""]);
  assert.equal(needText(all[1], missing(all[1], atHome([got("Cupboard", "beans"), got("Snacks", "Rice")]))), "Buy peppers and onions");
  // What is on the list is no longer said to be bought, and a ticked thing is bought, not on the list.
  const needs = [{ text: "2 lemons" }, { text: "Rice" }, { text: "Olive oil" }], says = (...list) => needText({ name: "Pot", ingredients: needs }, needs, list);
  assert.deepEqual([says(got("Produce", "Lemons")), says(got("Produce", "Lemons"), got("Pantry", "Rice"), got("Pantry", "Olive oil", true)), says(...["Lemons", "Rice", "Olive oil"].map((t) => got("Other", t, true)))], ["Buy rice and olive oil", "All on your list", "All bought"]);
});

test("the usual shop leaves out what is at home or on the list", () => {
  const usual = [got("Dairy + eggs", "Milk"), got("Pantry", "Olive oil"), got("Produce", "Apples"), got("Bakery", "Bread")];
  const { add, home } = usualShop(usual, [got("Cupboard", "olive oil"), got("Breakfast", "Bread", true)], [got("Produce", "2 apples", true)]);
  assert.deepEqual([add.map((a) => a.text), home.map((a) => a.text)], [["Milk", "Bread"], ["Olive oil"]]);
  assert.deepEqual([[], ["Olive oil"], ["Oil", "Rice"], ["Oil", "Rice", "Eggs", "Soap", "Salt"]].map(stillHome), ["", "Olive oil is still at home.", "Oil and Rice are still at home.", "Oil, Rice, Eggs and 2 more are still at home."]);
});

test("the times in a step", () => {
  const secs = (s) => timesIn(s).filter((p) => p.secs).map((p) => [p.text, p.secs]);
  assert.deepEqual(timesIn("Fry for 8 minutes until soft."), [{ text: "Fry for ", secs: 0 }, { text: "8 minutes", secs: 480 }, { text: " until soft.", secs: 0 }]);
  assert.deepEqual(secs("Bake 25-30 min, rest 1 hour 15 minutes, stir 30 seconds"), [["25-30 min", 1500], ["1 hour 15 minutes", 4500], ["30 seconds", 30]]);
  assert.deepEqual(secs("Wait half an hour, then 1.5 hours, or an hour in a 10-minute bath"), [["half an hour", 1800], ["1.5 hours", 5400], ["an hour", 3600], ["10-minute", 600]]);
  assert.deepEqual(secs("Heat the oven to 200C. Add 2 eggs, 5 mint leaves, 3 hams. Rest 48 hours. 0 minutes"), []);
  assert.equal(timesIn("Take 8 to 10 minutes").at(-1).secs, 480);
  assert.deepEqual([secs("Bake 1h30, then 2h15min, or 1h 30 min"), secs("1h30x, A1h30"), minutesOf("1h30")], [[["1h30", 5400], ["2h15min", 8100], ["1h 30 min", 5400]], [], 90]);
  assert.deepEqual([timesIn(""), [0, 1, 59_001, 3_725_000].map(clock)], [[], ["0:00", "0:01", "1:00", "1:02:05"]]);
});

test("halves and quarters in a step", () => {
  const mins = (s) => timesIn(s).filter((p) => p.secs).map((p) => p.secs / 60);
  for (const [s, ...is] of [["Rest 1/2 hour", 30], ["1/4 hour", 15], ["½ hour", 30], ["1½ hours", 90], ["1 1/2 hours", 90], ["2 and a half hours", 150], ["2 hours and a half", 150],
    ["Simmer for a quarter of an hour.", 15], ["three quarters of an hour", 45], ["an hour and a half", 90], ["an hour and 15 minutes", 75], ["half an hour", 30], ["an hour", 60], ["1/2 to 1 hour", 30], ["1 to 1 1/2 hours", 60], ["2 1/2 minutes", 2.5], ["Add 1/2 onion, 20 minutes", 20]])
    assert.deepEqual(mins(s), is, s);
  assert.deepEqual(["", "35", "35 min", " 1 1/2 hours ", "1 h 20 min", "-5", "0", "soon", "35 eggs", "10 min or 20 min"].map(minutesOf), [null, 35, 35, 90, 80, NaN, NaN, NaN, NaN, NaN]);
});

test("the screen stays on until the end, and never after it", async () => {
  const wait = () => new Promise((r) => setTimeout(r));
  const doc = Object.assign(new EventTarget(), { visibilityState: "visible" }), locks = [], told = [];
  const ask = async () => { const l = { released: false, release: async () => { l.released = true; } }; locks.push(l); return l; };
  const see = async (v) => { doc.visibilityState = v; doc.dispatchEvent(new Event("visibilitychange")); await wait(); };
  let end = stayAwake((on) => told.push(on), ask, doc);
  await wait();
  await see("visible");
  assert.equal(locks.length, 1, "one lock is enough");
  locks[0].released = true; // Windows takes it when the window hides
  await see("hidden");
  assert.equal(locks.length, 1);
  await see("visible");
  assert.equal(locks.length, 2);
  end();
  await see("visible");
  assert.deepEqual([locks.length, locks[1].released, told], [2, true, [true, true]]);
  end = stayAwake(undefined, ask, doc);
  end(); // closed before the answer
  await wait();
  assert.ok(locks[2].released);
  for (const no of [() => undefined, async () => { throw new Error("no"); }]) { told.length = 0; stayAwake((on) => told.push(on), no, doc)(); stayAwake((on) => told.push(on), no, doc); await wait(); assert.deepEqual(told, [false]); }
});

test("at the stove only a few words with one of the three in them count", () => {
  for (const [said, is] of [["Next.", "next"], ["Okay, next step", "next"], ["Go back.", "back"], ["Start the timer!", "timer"], ["I like this song very much and next week", ""], ["not next", ""], ["next, back", ""], ["Hmm.", ""], ["", ""]]) assert.equal(saidOf(said), is, said);
});
