// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { everyText, routineNow, wearToday } from "../src/lib/wellbeing/today-logic.ts";

test("the routine of the hour: morning until 17:00, then evening, and one with a step to do first", () => {
  const all = [{ name: "Morning glow", steps: ["Water"] }, { name: "Evening wind-down", steps: ["Phone away"] }];
  const at = (hour, on = [], list = all) => routineNow(list, (r, s) => on.includes(`${r}: ${s}`), hour)?.name;
  assert.deepEqual([at(7), at(16), at(17), at(23)], ["Morning glow", "Morning glow", "Evening wind-down", "Evening wind-down"]);
  assert.equal(at(8, ["Morning glow: Water"]), "Morning glow", "all done: it stays, so a tick can be taken back");
  const more = [...all, { name: "Lunch break", steps: ["Walk"] }];
  assert.equal(at(8, ["Morning glow: Water"], more), "Lunch break");
  assert.equal(routineNow(more, (r) => r === "Morning glow", 8, "Morning glow").name, "Morning glow", "the last tick does not take the card away");
  assert.equal(routineNow(more, () => false, 18, "Morning glow").name, "Evening wind-down");
  assert.equal(at(8, [], [{ name: "Morning", steps: [] }]), undefined);
});

test("a coat comes only when it is cold, and tomorrow brings other clothes", () => {
  const items = [["Coat", "Outerwear"], ["Knit", "Tops"], ["Shirt", "tops"], ["Jeans", "Bottoms"], ["Scarf", "Accessories"]].map(([name, category]) => ({ name, category }));
  const wear = (deg, day) => wearToday(items, deg, day).map((p) => p.name).join();
  assert.deepEqual([wear(4, 0), wear(4, 1), wear(20, 0), wear(null, 0)], ["Coat,Knit,Jeans", "Coat,Shirt,Jeans", "Knit,Jeans", "Knit,Jeans"]);
  assert.deepEqual(wearToday([], 4, 0), []);
});

test("how often a job comes", () => assert.deepEqual([{ every: 1, unit: "weeks" }, { every: 2, unit: "days" }].map(everyText), ["every week", "every 2 days"]));
