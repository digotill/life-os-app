import { test } from "node:test";
import assert from "node:assert/strict";
import { findWish } from "../src/lib/treat-logic.ts";

test("a treat finds the thing it names", () => {
  const all = [{ is: "game", name: "Hades II", source: "steam", id: "1" }, { is: "watch", name: "The Bear" }, { is: "watch", name: "Bear" }, { is: "shop", name: "Hades II" }, { is: "watch", name: "It" }];
  const name = (q) => { const w = findWish(all, q); return w && `${w.is} ${w.name}`; };
  assert.equal(name("hades ii"), "game Hades II");
  assert.equal(name("Next episode of the bear"), "watch The Bear");
  assert.equal(name("it"), "watch It");
  assert.equal(name("a walk, it is sunny"), undefined);
  assert.equal(name("Bearings"), undefined);
});
