// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { MENU, flipped, isTicked, onMenu, pickOne } from "../src/lib/wellbeing/selfcare-logic.ts";

test("24 ideas come with the app, none twice, none that the file would change", () => {
  const all = MENU.flatMap((g) => g.ideas);
  assert.equal(all.length, 24);
  assert.equal(new Set(all.map((t) => t.toLowerCase())).size, 24);
  for (const t of all) assert.ok(!t.includes("·") && t === t.trim().replace(/\s+/g, " "), t);
});

test("the menu leaves out what was put away and keeps his own", () => {
  const g = onMenu(["Bath with a book"], [MENU[0].ideas[0].toUpperCase()]);
  assert.deepEqual(g.map((x) => x.time), ["5 minutes", "20 minutes", "An hour", "Yours"]);
  assert.equal(g[0].ideas.length, MENU[0].ideas.length - 1);
  assert.deepEqual(g[3].ideas, ["Bath with a book"]);
});

test("a tick turns round, whatever its capitals", () => {
  const on = flipped(["Evening: Tea"], "Morning", "Water");
  assert.deepEqual(on, ["Evening: Tea", "Morning: Water"]);
  assert.ok(isTicked(on, "morning", "WATER"));
  assert.deepEqual(flipped(on, "morning", "water"), ["Evening: Tea"]);
});

test("picking never repeats the last one while there is another", () => {
  const g = [{ time: "5 minutes", ideas: ["a", "b"] }];
  for (const r of [0, 0.5, 0.999]) assert.equal(pickOne(g, "a", r).text, "b");
  assert.equal(pickOne([{ time: "Yours", ideas: ["a"] }], "a").text, "a");
  assert.equal(pickOne([{ time: "Yours", ideas: [] }]), null);
});
