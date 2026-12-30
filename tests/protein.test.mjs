// Run: npm test. The protein of a dish, worked out from its ingredients.
import { test } from "node:test";
import assert from "node:assert/strict";
import { proteinIn, proteinOf, proteinText } from "../src/lib/wellbeing/protein.ts";

const g = (t) => { const p = proteinIn(t); return p === null ? null : Math.round(p); };
test("an amount in weight, spoons, cups, tins and pieces", () => {
  assert.deepEqual(["500g chicken breast", "1 lb Shrimp", "2 eggs", "3 tbsp peanut butter", "1 cup Greek yogurt", "2 (400g) tins chickpeas", "1 tin tuna", "4 (650g) Chicken Thighs", "1/2 kg minced beef", "1½ kg chicken"].map(g), [105, 91, 13, 11, 23, 60, 25, 124, 100, 181]);
});
test("words that only sound like it have none", () => {
  assert.deepEqual(["500ml chicken stock", "2 tbsp fish sauce", "2 egg plants", "1 tsp salt", "200g green beans", "3 tbsp oyster sauce"].map(g), [0, 0, 0, 0, 4, 0]);
});
test("no amount of what matters: no number at all", () => {
  assert.equal(g("Salmon"), null);
  assert.equal(g("Milk"), 0);
  assert.equal(g("Grated parmesan to serve"), 0);
  assert.equal(proteinOf([{ text: "Salmon" }, { text: "2 eggs" }]), null);
  assert.equal(proteinText({ ingredients: [{ text: "Salmon" }] }), "");
});
test("for each when somebody says for how many, else in all", () => {
  const ingredients = [{ text: "400 g chicken breast" }, { text: "200 g rice" }, { text: "1 onion" }];
  assert.equal(proteinText({ ingredients, serves: 2 }), "about 50 g protein each");
  assert.equal(proteinText({ ingredients }), "about 100 g protein in all, or 2 plates of 40 g");
  assert.equal(proteinText({ ingredients: [{ text: "1 apple" }] }), "");
});
