// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { nextUp, plansOf, whenSaid, whenText } from "../src/lib/gym/days.ts";
import { parseWhen } from "../src/lib/calendar/gymdays.ts";

const now = new Date(2026, 11, 23, 12), today = "2026-12-23"; // a Wednesday
const due = (name, date) => ({ routine: { name }, date });

test("the chosen days and time become the line that the calendar reads", () => {
  assert.equal(whenText([3, 0], 18 * 60), "Mon, Thu 18:00");
  assert.equal(whenText([], 18 * 60), "18:00");
  assert.equal(whenText([6], null), "Sun");
  assert.equal(whenText([], null), "");
  for (const w of [{ days: [0, 2, 4], at: 425 }, { days: [], at: 0 }, { days: [0, 1, 2, 3, 4, 5, 6], at: null }]) assert.deepEqual(parseWhen(whenText(w.days, w.at)), w);
});

test("next is the first planned day that is not done", () => {
  const all = [{ name: "Push", when: "Wed, Fri 18:00" }, { name: "Legs", when: "Thu" }];
  assert.deepEqual(nextUp(all, [], due("Push", today), now), { name: "Push", day: today, at: 1080, done: false });
  assert.deepEqual(nextUp(all, [{ date: today, routine: "push" }], due("Legs", "2026-12-25"), now), { name: "Legs", day: "2026-12-24", at: null, done: false });
});

test("a routine without days keeps its turn among those with days", () => {
  const all = [{ name: "Push", when: "Fri 18:00" }, { name: "Pull", when: null }];
  assert.equal(nextUp(all, [], due("Pull", today), now).name, "Pull");
  assert.equal(nextUp(all, [], due("Pull", "2026-12-26"), now).name, "Push");
  assert.equal(nextUp(all, [], due("Push", today), now).day, "2026-12-25", "Push has days, so it waits for Friday");
  assert.deepEqual(nextUp([{ name: "Pull", when: "19:00" }], [], due("Pull", today), now), { name: "Pull", day: today, at: 1140, done: false });
  assert.equal(nextUp([], [], null, now), null);
});

test("a week of plans starts today, not before", () => {
  const all = [{ name: "Push", when: "Mon, Wed, Sat" }];
  assert.deepEqual(plansOf(all, [], null, new Date(2026, 11, 21), today).map((p) => p.day), [today, "2026-12-26"]);
});

test("the day of a plan in words", () => {
  const say = (day, at) => whenSaid({ day, at }, today);
  assert.deepEqual([say(today, 1080), say("2026-12-24", null), say("2026-12-25", 1140), say("2027-01-04")], ["today at 18:00", "tomorrow", "on Friday at 19:00", "on 4 January"]);
});
