// The first-time setup (src/lib/setup): when it asks, its order, and the folders it offers.
import assert from "node:assert/strict";
import { test } from "node:test";
import { QUESTIONS, STEPS, beside, knows, mayAsk, numberOf, placesOf } from "../src/lib/setup/setup-logic.ts";

test("only a first start asks, also after it was closed halfway, and a phone never does", () => {
  assert.equal(mayAsk({ first: true, half: false, desk: true }), true);
  assert.equal(mayAsk({ first: false, half: true, desk: true }), true);
  assert.equal(mayAsk({ first: false, half: false, desk: true }), false);
  assert.equal(mayAsk({ first: true, half: true, desk: false }), false);
});

test("somebody who has settings is not new", () => {
  assert.equal(knows({ user_name: "Ana" }), true);
  assert.equal(knows({ hidden_pages: [] }), true);
  assert.equal(knows({}) || knows({ pill: {}, updates_cities: [] }), false, "what the app writes by itself says nothing");
});

test("the steps go on and back, and stop at the ends", () => {
  assert.equal(beside("hello", -1), "hello");
  assert.equal(beside("done", 1), "done");
  assert.equal(beside(beside("look", 1), -1), "look");
  assert.deepEqual([numberOf("hello"), numberOf("name"), numberOf(STEPS.at(-2)), numberOf("done")], [0, 1, QUESTIONS, 0]);
});

test("the folders: OneDrive only when it is there, and one of your own once", () => {
  const home = { path: "C:\\U\\OneDrive", chosen: false, onedrive: "C:\\U\\OneDrive", documents: "C:\\U\\Documents\\Life OS files", used: false };
  assert.deepEqual(placesOf(home, "").map((p) => p.label), ["OneDrive", "Documents"]);
  assert.deepEqual(placesOf({ ...home, onedrive: null, path: home.documents }, "").map((p) => p.label), ["Documents"]);
  assert.deepEqual(placesOf(home, "D:\\Mine\\").map((p) => p.label), ["OneDrive", "Documents", "Mine"]);
  assert.equal(placesOf(home, "c:\\u\\onedrive\\").length, 2, "the same folder in other letters");
});
