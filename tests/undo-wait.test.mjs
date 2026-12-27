import test from "node:test";
import assert from "node:assert/strict";
import { waiting } from "../src/lib/undo-wait.ts";

test("a delete that cannot come back waits until the Undo bar is gone, and goes once", () => {
  const said = [], w = waiting(), del = (name) => () => said.push(name);
  w.hold(del("Dentist"));
  assert.deepEqual(said, [], "the bar still stands");
  w.go(); w.go(); // its time is over, then its cross
  assert.deepEqual(said, ["Dentist"]);

  w.hold(del("Lunch"));
  w.drop(); // Undo
  w.go();
  assert.deepEqual(said, ["Dentist"]);

  w.hold(del("Gym"));
  w.hold(del("Coffee")); // the next bar takes the place of the first
  assert.deepEqual(said, ["Dentist", "Gym"]);
  w.hold(); // a bar with nothing to wait for
  assert.deepEqual(said, ["Dentist", "Gym", "Coffee"]);
});
