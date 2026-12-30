// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { everyText, freeEvenings, isDate, newSections, offersFor, routineNow } from "../src/lib/wellbeing/today-logic.ts";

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

test("how often a job comes", () => assert.deepEqual([{ every: 1, unit: "weeks" }, { every: 2, unit: "days" }, { every: 1, unit: "months" }, { every: 6, unit: "months" }].map(everyText), ["every week", "every 2 days", "every month", "every 6 months"]));

test("a section is offered once, and its things while they are not on it", () => {
  assert.deepEqual(newSections([]), ["Me", "My room", "My partner", "Health", "Family", "Friends", "Clothes", "Laptop and files"]);
  assert.deepEqual(newSections(["Bedroom", "me", "Laundry", "Computer"]), ["My partner", "Health", "Family", "Friends"]);
  assert.ok(offersFor("Bedroom", ["make the BED"]).every((t) => t.name !== "Make the bed") && offersFor("Bedroom", []).length === 6);
  assert.deepEqual(offersFor("Bedroom", ["Change sheets", "dust shelves", "Clear my desk"]).map((t) => t.name), ["Make the bed", "Clean the room", "Wash the windows"]); // without the small words it is the same thing
  assert.deepEqual(offersFor("Car", []), []);
  for (const r of ["Bathroom", "Living room"]) assert.deepEqual(offersFor(r, []), [], r); // no bed to make there
  assert.ok(newSections(["Bathroom"]).includes("My room") && !newSections(["Leo's room"]).includes("My room"));
});

test("a date is known by its words, and a free evening has two hours or more", () => {
  assert.deepEqual([["My partner", "Plan a date"], ["Us", "Date night"], ["My partner", "A date out"], ["Kitchen", "Look at the expiry date"], ["My partner", "Bring flowers"], ["My partner", "Update the laptop"]].map((x) => isDate(...x)), [true, true, true, false, false, false]);
  const at = (d, h, m = 0) => new Date(2026, 11, 28 + d, h, m), ev = (a, b, all_day = false) => ({ start: a.toISOString(), end: b.toISOString(), all_day });
  const free = freeEvenings([ev(at(1, 17), at(1, 19)), ev(at(2, 20), at(2, 21, 30)), ev(at(3, 0), at(4, 0), true), ev(at(4, 18), at(4, 20)), ev(at(4, 19), at(4, 22)), ev(at(5, 16), at(6, 20, 30))], at(0, 18, 40));
  assert.equal(free.length, 12);
  assert.deepEqual(free.slice(0, 5).map((f) => `${f.day} ${f.start}-${f.end}`), ["2026-12-28 20:00-23:00", "2026-12-29 19:00-23:00", "2026-12-30 18:00-20:00", "2026-12-31 18:00-23:00", "2027-01-03 20:30-23:00"]);
  assert.equal(freeEvenings([], at(0, 22))[0].day, "2026-12-29", "too late for tonight");
});
