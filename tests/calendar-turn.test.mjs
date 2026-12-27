import { test } from "node:test";
import assert from "node:assert/strict";
import { between, eased, inside, placeOf, pose, round, shown } from "../src/lib/calendar/turn.ts";

const box = (left, top, width, height) => ({ left, top, width, height });
const DAY = new Date(2026, 11, 9); // a Wednesday

test("the card starts slowly, is nine tenths there when the hours come, and ends on its box", () => {
  assert.equal(eased(0), 0);
  assert.equal(eased(1), 1);
  assert.equal(eased(2), 1);
  assert.ok(eased(110 / 280) > 0.82 && eased(110 / 280) < 0.95, String(eased(110 / 280)));
  for (let t = 0, last = -1; t <= 1; t += 0.05) { assert.ok(eased(t) > last); last = eased(t); }
  assert.equal(shown(0.25), eased(0.25)); // on a frame
  assert.ok(Math.abs(shown(0.225) - (eased(0.2) + eased(0.25)) / 2) < 1e-9); // between two of them
  assert.equal(shown(1), 1);
  assert.deepEqual(between(box(0, 0, 10, 10), box(100, 50, 30, 20), 0.5), box(50, 25, 20, 15));
});

test("a view stands in a wider one as a day, a week or a month, and never in Details", () => {
  assert.deepEqual(placeOf("month", "day", DAY), { days: ["2026-12-09"] });
  assert.deepEqual(placeOf("week", "day", DAY), { days: ["2026-12-09"] });
  assert.deepEqual(placeOf("month", "week", DAY).days, ["2026-12-07", "2026-12-08", "2026-12-09", "2026-12-10", "2026-12-11", "2026-12-12", "2026-12-13"]);
  assert.deepEqual(placeOf("year", "month", DAY), { month: "2026-12" });
  assert.equal(placeOf("details", "month", DAY), null);
  assert.equal(placeOf("day", "month", DAY), null); // the narrower one has no place for the wider one
});

test("the seven days of a week make one box, and a box that lies mostly out of sight is none", () => {
  assert.deepEqual(round([box(0, 10, 50, 40), box(50, 10, 50, 60)]), box(0, 10, 100, 60));
  assert.equal(round([]), null);
  assert.deepEqual(inside(box(0, 90, 50, 100), box(0, 0, 500, 150)), box(0, 90, 50, 60));
  assert.equal(inside(box(0, 120, 50, 100), box(0, 0, 500, 150)), null);
  assert.deepEqual(inside(box(0, 300, 300, 900), box(0, 0, 360, 500)), box(0, 300, 300, 200)); // a full day on a phone
  assert.equal(inside(box(0, 900, 50, 100), box(0, 0, 500, 150)), null);
});

test("the corners of the card stay round however it is stretched", () => {
  const p = pose(box(110, 60, 100, 50), box(10, 10, 200, 200), 10);
  assert.equal(p.transform, "translate(100.00px, 50.00px) scale(0.50000, 0.25000)");
  assert.equal(p.clipPath, "inset(0px round 20.00px / 40.00px)"); // half as wide, a quarter as high: 10 px again on the screen
});
