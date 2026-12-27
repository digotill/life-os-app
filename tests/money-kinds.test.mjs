// The drawing of a kind is found by its name. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { kindIcon } from "../src/lib/money/kinds.ts";

test("kinds have their own drawing, and one that nobody knows has the tag", () => {
  const tag = kindIcon("Zzz"), l = ["Rent", "Groceries", "Eating out", "Transport", "Subscriptions", "Clothes", "Fun", "Health", "Uncategorised"].map(kindIcon);
  assert.equal(new Set([tag, ...l]).size, 10);
  assert.equal(kindIcon(" eating OUT "), kindIcon("Takeaway"));
  assert.ok(kindIcon("Scarves") === tag && kindIcon("Education") !== kindIcon("Cat food"), "words inside other words do not count");
});
