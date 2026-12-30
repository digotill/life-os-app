import { test } from "node:test";
import assert from "node:assert/strict";
import { byTag, letterOf, photosSay, soonSays, stateSays, together } from "../src/lib/people/people-logic.ts";

const who = (id, name, photos) => ({ id, name, photos, face: "" });

test("everyone in the list gets their face, whatever the capitals, most photos first", () => {
  const { all, strangers } = together([{ name: "Zoe" }, { name: "Mum" }, { name: "Ana" }], { people: [who(1, "mum", 9)], strangers: [who(2, "", 4)], ask: [], hidden: [] });
  assert.deepEqual(all.map((o) => [o.name, o.who?.id]), [["Mum", 1], ["Ana", undefined], ["Zoe", undefined]]);
  assert.deepEqual(strangers.map((w) => w.id), [2]);
});

test("people stand under their tag, the largest group first, and one tag alone needs no heading", () => {
  const p = (name, relation) => ({ name, person: { relation } }), says = (l) => byTag(l).map((g) => `${g.tag}: ${g.all.map((o) => o.name).join()}`);
  assert.deepEqual(says([p("Bo", ""), p("Leo", "Friend"), p("Mum", "Family"), p("Dad", "family")]), ["Family: Mum,Dad", "Friend: Leo", "Others: Bo"]);
  assert.deepEqual(says([p("Bo", ""), p("Al", "")]), [": Bo,Al"]);
  assert.deepEqual(byTag([]), []);
});

test("a name whose line was deleted by hand is a stranger again, and keeps the name", () => {
  assert.deepEqual(together([], { people: [who(1, "Leo", 9)], strangers: [], ask: [], hidden: [] }).strangers.map((w) => w.name), ["Leo"]);
});

test("the search says what it does, and nothing when it is done or never began", () => {
  const s = (o) => stateSays({ on: true, step: "look", done: 1200, all: 5000, left: 34, problem: "", ...o });
  assert.equal(stateSays({ on: true, step: "get", done: 40, all: 100, left: 0, problem: "" }, ["Getting the photo finder", "Looking"]), "Getting the photo finder, 40%.");
  assert.equal(s({}), "Looking for faces: 1,200 of 5,000 photos, about 34 minutes left.");
  assert.equal(s({ left: 0 }), "Looking for faces: 1,200 of 5,000 photos.");
  assert.equal(s({ left: 150 }), "Looking for faces: 1,200 of 5,000 photos, about 3 hours left.");
  assert.equal(s({ on: false }), "Paused at 1,200 of 5,000 photos.");
  assert.deepEqual([s({ step: "done" }), s({ on: false, step: "", done: 0, all: 0 }), s({ problem: "No internet." })], ["", "", "No internet."]);
});

test("a search that waits says why", () => {
  const s = (why) => stateSays({ on: true, step: "wait", done: 1200, all: 5000, left: 0, problem: "", why });
  assert.equal(s("battery"), "Waiting for the charger, at 1,200 of 5,000 photos.");
  assert.equal(s("words"), "Waiting until the search for things is done, at 1,200 of 5,000 photos.");
  assert.equal(s(undefined), "Waiting for a quiet moment, at 1,200 of 5,000 photos.");
});

test("small words", () => {
  assert.deepEqual([photosSay(1), photosSay(1289), soonSays(0), soonSays(1), soonSays(5)], ["1 photo", "1,289 photos", "Birthday today", "Birthday tomorrow", "Birthday in 5 days"]);
  assert.deepEqual([letterOf(" élan"), letterOf("")], ["É", ""]);
});
