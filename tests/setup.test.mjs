// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { steps, setFacts, firstLaunch, UNKNOWN } from "../src/lib/overview/setup.ts";

const left = (s) => s.filter((x) => x.done === false).map((x) => x.title);

const none = { palette: false, calendar: false, habits: 0, money_set: false, births: 0, calPeriod: null };
const all = { palette: true, calendar: true, habits: 3, money_set: true, births: 1, calPeriod: false };

test("nothing set up leaves every known step", () => {
  const s = steps(none);
  assert.equal(s.length, 6);
  assert.equal(left(s).length, 5); // periods are unknown without the calendar
});

test("steps tick from data", () => {
  const s = steps(all);
  assert.deepEqual(s.map((x) => !!x.done), [true, true, true, true, true, false]);
  assert.equal(left(s).length, 1);
});

test("the look is chosen on the page itself", () => {
  assert.deepEqual(steps(none).filter((x) => x.inline).map((x) => x.inline), ["look"]);
});

test("a birth date in people.md ticks birthdays", () => {
  assert.equal(steps({ ...none, births: 1 }).find((x) => x.title === "Add birthdays").done, true);
});

test("the look counts when both halves of it were chosen", () => {
  assert.equal(setFacts(true, false).palette, false);
  assert.equal(setFacts(true, true).palette, true);
});

test("Start here opens only on a first launch", () => {
  assert.equal(firstLaunch(false, false), true);
  assert.equal(firstLaunch(true, false), false);
  assert.equal(firstLaunch(false, true), false);
});

test("before anything is read, every step shows and none says it is left", () => {
  const all = steps({ palette: true, ...UNKNOWN });
  assert.equal(all.length, steps(none).length);
  assert.equal(left(all).length, 0);
  assert.deepEqual(left(steps({ palette: true, ...UNKNOWN, habits: 0 })), ["Add 2 or 3 habits"]);
});
