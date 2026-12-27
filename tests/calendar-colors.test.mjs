import { test } from "node:test";
import assert from "node:assert/strict";
import { apart, colored } from "../src/lib/calendar/colors.ts";

const c = (id, color, primary = false) => ({ id, color, primary });
const same = [c("me", "#9fe1e7", true), c("birthdays", "#9a9cff"), c("uni", "#9a9cff"), c("work", "#9a9cfe")];

test("near-equal calendar colours move apart, the first keeps its own", () => {
  const out = colored(same, {});
  assert.equal(out[0].color, "#9fe1e7");
  assert.equal(out[1].color, "#9a9cff");
  for (const a of out) for (const b of out) if (a !== b) assert.ok(apart(a.color, b.color) >= 35, `${a.id} ${a.color} ${b.id} ${b.color}`);
});

test("colours do not depend on the list order, and a pick wins", () => {
  const by = (l) => Object.fromEntries(l.map((x) => [x.id, x.color]));
  assert.deepEqual(by(colored([...same].reverse(), {})), by(colored(same, {})));
  assert.equal(by(colored(same, { uni: "#4f9a3f" })).uni, "#4f9a3f");
});
