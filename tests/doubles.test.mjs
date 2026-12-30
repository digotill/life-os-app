// Double photos: what the page counts and says (media/doubles-logic.ts).
import assert from "node:assert/strict";
import { test } from "node:test";
import { factsSay, goesSay, kept, pickOf, pieces, presses, spare, without } from "../src/lib/media/doubles-logic.ts";

const item = (key, size = 1_000_000, w = 4000, h = 3000) => ({ key, size, w, h, name: key, path: `${key}.jpg`, film: "" });
const list = { same: [{ items: [item("a"), item("b", 200_000), item("c", 300_000)], sure: true, loses: "" }, { items: [item("d"), item("e")], sure: false, loses: "film" }], near: [[item("f"), item("g"), item("h")]], colour: [[item("a"), item("k")], [item("f"), item("l")]] };

test("only copies that lose nothing are counted for the one press, and none in other colours", () => {
  assert.deepEqual(spare(list.same), { n: 2, bytes: 500_000 });
  assert.equal(goesSay(list.same[0]), "2 copies, JPG, 500 KB");
  assert.match(goesSay(list.same[1]), /live film/);
  assert.equal(factsSay(item("x", 3_200_000)), "4000 × 3000, JPG, 3 MB");
  assert.equal(factsSay(item("x", 3_200_000, 0, 0)), "JPG, 3 MB", "one in the cloud says no size it does not know");
});

test("each part has its own press, and it asks first when more than a copy goes", () => {
  const at = (l, ...n) => l.map((k, i) => ({ ...item(k), stays: n.includes(i) }));
  const l = { same: [{ items: at(["a", "b"], 0), sure: true, loses: "" }, { items: at(["c", "d", "e"], 0), sure: false, loses: "edit" }, { items: at(["f", "g"], 0), sure: false, loses: "day" }], near: [at(["h", "i", "j"], 1, 2), at(["k", "l"], 0, 1)], colour: [at(["m", "n"], 0)] };
  assert.deepEqual(presses(l, "same").map((p) => [p.key, p.n, !!p.ask]), [["sure", 1, false], ["edit", 2, false], ["own", 1, true]]);
  assert.deepEqual(presses(l, "near").map((p) => [p.picks, p.title, !!p.ask]), [[[{ keep: "i", go: ["h"] }], "1 photo can go, 1 MB", true]], "where all stay nothing goes");
  assert.deepEqual(presses(l, "colour").map((p) => [p.part, p.picks]), [["colour", [{ keep: "m", go: ["n"] }]]]);
  assert.deepEqual(presses({ same: [], near: [at(["x", "y"])], colour: [] }, "near"), [], "never a group of which none would stay");
});

test("one of a group always stays, whichever he keeps", () => {
  const l = list.same[0].items;
  assert.deepEqual(pickOf(l), { keep: "a", go: ["b", "c"] });
  assert.deepEqual(pickOf(l, 2), { keep: "c", go: ["a", "b"] });
});

test("a group that went leaves the list, and one photo alone is no group", () => {
  assert.equal(without(list, new Set(["b", "c"])).same.length, 1);
  assert.deepEqual(without(list, new Set(["b"])).same[0].items.map((i) => i.key), ["a", "c"]);
  assert.equal(without(list, new Set(["a"])).same.length, 1, "the best one went: the next look picks another");
  assert.equal(without(list, new Set(["f", "g"])).near.length, 0);
  assert.equal(without(list, new Set(["f"])).same[0], list.same[0], "what did not change is not drawn again");
  assert.equal(kept(list, list.near[0]).near.length, 0);
  assert.equal(kept(list, list.same[1].items).same.length, 1);
  // One photo may stand first in two groups, and only the one he keeps goes.
  assert.deepEqual([kept(list, list.near[0]).colour.length, kept(list, list.colour[1]).near.length, kept(list, list.colour[1]).colour.length], [2, 1, 1]);
  assert.equal(without(list, new Set(["k"])).colour.length, 1);
  assert.deepEqual(pieces([1, 2, 3, 4, 5], 2), [[1, 2], [3, 4], [5]]);
});
