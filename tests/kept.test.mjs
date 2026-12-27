import test from "node:test";
import assert from "node:assert/strict";
import { keeper } from "../src/lib/calendar/kept.ts";

test("a new event's words wait for the next new card, until they are dropped", () => {
  const card = keeper();
  const a = card(null);
  assert.equal(a.get(), undefined);
  a.set("Dentist"); a.close(); // a click outside
  const b = card(null);
  assert.equal(b.get(), "Dentist");
  b.set(); b.close(); // Cancel
  assert.equal(card(null).get(), undefined);
});

test("two new cards: Cancel on one leaves the words of the other", () => {
  const card = keeper();
  const a = card(null);
  a.set("First one");
  const b = card(null); // New is pressed while the first card is open
  assert.equal(b.get(), undefined, "it does not take the words of the first");
  a.close();
  b.set("Second one");
  assert.equal(a.get(), "First one");
  b.set(); b.close(); // Cancel
  const c = card(null);
  assert.equal(c.get(), "First one");
  c.close();
  assert.equal(card(null).get(), "First one");
});

test("both wait, the last one first; a save that failed puts its own words back", () => {
  const card = keeper();
  const a = card(null), b = card(null);
  a.set("First"); b.set("Second"); a.close(); b.close();
  const c = card(null);
  assert.equal(c.get(), "Second");
  c.set(); c.close(); // Save: the card is closed, the save has not answered yet
  c.set("Second"); // and says no
  assert.equal(card(null).get(), "Second");
  assert.equal(card(null).get(), "First");
  assert.equal(card(null).get(), undefined, "each one is in one card only");
});

test("changes to an old event wait for that event", () => {
  const card = keeper();
  card("a").set({ title: "Lunch with Sam" });
  assert.deepEqual(card("a").get(), { title: "Lunch with Sam" });
  assert.equal(card("b").get(), undefined);
  assert.equal(card(null).get(), undefined);
  card("a").set();
  assert.equal(card("a").get(), undefined);
});
