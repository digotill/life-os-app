// The plan of a trip: by day, in the calendar at the hour of the place, and the town in its name (src/lib/life/life-logic.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { byDay, mapsLink, moment, times, townIn } from "../src/lib/life/life-logic.ts";

test("things stand under their day, and what has none goes last", () => {
  const s = (day, title) => ({ day, title });
  assert.deepEqual(byDay([s("", "a"), s("2027-01-10", "b"), s("2027-01-09", "c"), s("2027-01-10", "d")]).map((g) => [g.day, g.steps.map((x) => x.title).join("")]), [["2027-01-09", "c"], ["2027-01-10", "bd"], ["", "a"]]);
});
test("the town is guessed from the name of the trip", () => {
  for (const [name, town] of [["Lisbon long weekend", "Lisbon"], ["Kyoto in spring", "Kyoto"], ["Lisbon", "Lisbon"], ["A week in New York", "New York"], ["New Year in Rome", "Rome"], ["Trip to Rome 2027", "Rome"], ["Long weekend", ""], ["", ""]]) assert.equal(townIn(name), town, name);
});
test("a thing without an end is an hour long, and one past midnight ends the next day", () => {
  assert.deepEqual(times({ day: "2027-01-31", start: "18:00", end: "" }), { start: "2027-01-31T18:00", end: "2027-01-31T19:00" });
  assert.deepEqual(times({ day: "2027-01-31", start: "23:30", end: "01:15" }), { start: "2027-01-31T23:30", end: "2027-02-01T01:15" });
  assert.equal(times({ day: "", start: "18:00", end: "" }), null);
  assert.equal(times({ day: "2027-01-31", start: "", end: "" }), null);
});
test("an hour in the place is the same moment at home, also around a change of the clocks", () => {
  assert.equal(moment("2027-01-10T18:00", "America/New_York"), "2027-01-10T23:00:00.000Z");
  assert.equal(moment("2027-07-10T18:00", "Europe/London"), "2027-07-10T17:00:00.000Z");
  assert.equal(moment("2027-03-28T03:00", "Europe/London"), "2027-03-28T02:00:00.000Z");
  assert.equal(moment("2027-03-28T00:30", "Europe/London"), "2027-03-28T00:30:00.000Z");
});
test("a place opens on the map with its town, and its words cannot change the address", () => {
  const q = (l) => { const u = new URL(l); assert.equal(u.origin + u.pathname, "https://www.google.com/maps/search/"); assert.deepEqual([...u.searchParams.keys()], ["api", "query"]); return u.searchParams.get("query"); };
  assert.equal(q(mapsLink("Miradouro da Graça", "Lisbon")), "Miradouro da Graça, Lisbon");
  assert.equal(q(mapsLink("Lisbon Oceanarium", "Lisbon")), "Lisbon Oceanarium");
  assert.equal(q(mapsLink("Bar & Grill #1?x=2", "")), "Bar & Grill #1?x=2");
});
