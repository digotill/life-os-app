// A window that ended without a word: a typed line stands in its field again, and is written down only while it is in no file.
import test from "node:test";
import assert from "node:assert/strict";
import { comeBack, loose, placed, placeless, waiting } from "../src/lib/shell/loose.ts";

test("words come back to their place, also when its page loads later", () => {
  const plan = { text: "" }, trip = { text: "" };
  loose.add(() => plan.text, "plan", () => ({ text: plan.text }), (v) => (plan.text = v.text));
  comeBack({ plan: { text: "call mum" }, trip: { text: "Rome" } });
  assert.equal(plan.text, "call mum");
  assert.deepEqual(placed(), { trip: { text: "Rome" }, plan: { text: "call mum" } }, "what waits is still written down");
  loose.add(() => trip.text, "trip", () => ({ text: trip.text }), (v) => (trip.text = v.text));
  assert.equal(trip.text, "Rome");
  assert.deepEqual(waiting(), {});
  plan.text = trip.text = "";
  assert.deepEqual(placed(), {}, "sent words are not kept");
});

test("words that were typed meanwhile win, and a line without a place is named", () => {
  let box = "new";
  loose.add(() => box, "box", undefined, (v) => (box = v));
  loose.add(() => "lost line");
  comeBack({ box: "old" });
  assert.equal(box, "new");
  assert.deepEqual(placeless(), ["lost line"]);
});
