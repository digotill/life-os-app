// The paper scene on the card of a trip, from the trip's own words.
import assert from "node:assert/strict";
import { test } from "node:test";
import { sceneOf } from "../src/lib/life/scene.ts";

test("the place in the name decides", () => {
  for (const [name, is] of [["Lisbon long weekend", "city"], ["Kyoto in spring", "city"], ["Cornwall weekend", "sea"], ["Ski week in the Alps", "mountains"], ["Tuscany with friends", "country"], ["New York", "city"], ["São Paulo", "city"], ["Mum's birthday", "hills"], ["Newquay", "hills"], ["", "hills"]]) assert.equal(sceneOf({ name }), is, name);
});

test("the plan and the bag speak when the name says nothing", () => {
  const packing = ["Swimsuit", "Sunscreen", "Hiking boots"].map((text) => ({ text }));
  assert.equal(sceneOf({ name: "Summer", plan: "", packing }), "sea");
  assert.equal(sceneOf({ name: "Summer", plan: "Two hikes, one summit, sleep in the hut", packing }), "mountains");
  assert.equal(sceneOf({ name: "Lisbon", plan: "Beach, sea, boat, island, surf", packing }), "city");
});

test("a word counts whole and once", () => {
  assert.equal(sceneOf({ name: "Season", plan: "seasoning, farmer" }), "hills");
  assert.equal(sceneOf({ name: "x", plan: "beach beach beach beach. museum, tram" }), "city");
});

test("a word that is a place and a daily word too counts in the name only", () => {
  assert.equal(sceneOf({ name: "Weekend away", plan: "6 Mar: train. Split the bill", packing: [{ text: "Bath towel" }] }), "hills");
  assert.equal(sceneOf({ name: "Bath" }), "city");
  assert.equal(sceneOf({ name: "Split and Hvar" }), "sea");
});
