// Run: npm test.
process.env.TZ = "Europe/London";

import { test } from "node:test";
import assert from "node:assert/strict";
import { strengths, total, finished, monthCells, focusTotals, focused, plus, monday, hm, between, clock } from "../src/lib/plan-logic.ts";

test("dates step over the clock change", () => {
  assert.equal(plus("2026-03-28", 2), "2026-03-30");
  assert.equal(plus("2026-10-24", 2), "2026-10-26");
  assert.equal(between("2026-03-28", "2026-03-30"), 2);
  assert.equal(monday("2026-12-20"), "2026-12-14");
  assert.equal(monday("2026-12-21"), "2026-12-21");
});

test("a focus session keeps every whole minute, also when it stops early", () => {
  const start = new Date(2026, 11, 19, 14, 5).getTime(), end = start + 45 * 60_000, at = (min) => focused(start, end, start + min * 60_000);
  assert.deepEqual(at(40.9), { date: "2026-12-19", time: "14:05", minutes: 40, what: "" });
  assert.equal(at(1).minutes, 1);
  assert.equal(at(0.99), null);
  assert.equal(at(45).minutes, 45);
  assert.equal(at(500).minutes, 45, "a laptop that slept does not count the night");
  assert.equal(at(-3), null, "a clock that was set back");
});

const strength = (...a) => Math.round(strengths(...a).at(-1) ?? 0);
test("strength grows with ticks and never falls to nothing", () => {
  const ticks = { "2026-12-15": ["Read"], "2026-12-16": ["read"], "2026-12-17": ["Read"], "2026-12-18": ["Read", "Walk"], "2026-12-10": ["Read"] };
  assert.equal(strength(ticks, "Nope", "2026-12-19"), 0);
  assert.equal(strength(ticks, "Read", "2026-12-19"), strength(ticks, "Read", "2026-12-18"), "an unticked today takes nothing off");
  assert.ok(strength(ticks, "Read", "2026-12-20") < strength(ticks, "Read", "2026-12-19"), "a missed day takes a little off");
  assert.ok(strength(ticks, "Read", "2026-12-20") > 0, "and never all of it");
  assert.equal(strength(ticks, "Read", "2026-12-20", { "2026-12-19": {} }), strength(ticks, "Read", "2026-12-19"), "a low day waits");
  assert.equal(strengths(ticks, "Read", "2026-12-18").length, 9, "one for each day from the first tick");
  assert.equal(total(ticks, "Read"), 5);
  const run = (n) => Object.fromEntries(Array.from({ length: n }, (_, i) => [plus("2026-01-01", i), ["Read"]]));
  assert.equal(strength(run(13), "Read", plus("2026-01-01", 12)), 50, "13 days make half");
  assert.ok(strength(run(90), "Read", plus("2026-01-01", 89)) > 98);
});

test("a goal is finished when all its steps are done", () => {
  assert.equal(finished({ steps: [] }), false, "no steps yet");
  assert.equal(finished({ steps: [{ done: true }, { done: false }] }), false);
  assert.equal(finished({ steps: [{ done: true }, { done: true }] }), true);
});

test("month grid is Monday first", () => {
  const dec = monthCells(2026, 11);
  assert.deepEqual(dec[0], [null, "2026-12-01", "2026-12-02", "2026-12-03", "2026-12-04", "2026-12-05", "2026-12-06"]);
  assert.equal(dec.flat().filter(Boolean).length, 31);
  assert.equal(monthCells(2026, 1).flat().filter(Boolean).length, 28);
});

test("focus totals", () => {
  const log = [
    { date: "2026-12-19", time: "09:00", minutes: 25, what: "" },
    { date: "2026-12-19", time: "10:00", minutes: 25, what: "" },
    { date: "2026-12-14", time: "10:00", minutes: 60, what: "" },
    { date: "2026-12-13", time: "10:00", minutes: 45, what: "" },
  ];
  const t = focusTotals(log, "2026-12-19");
  assert.equal(t.today, 50);
  assert.equal(t.week, 110);
  assert.equal(t.days.length, 7);
  assert.deepEqual(t.days[0], { date: "2026-12-13", minutes: 45 });
  assert.equal(hm(95), "1h 35m");
  assert.equal(hm(120), "2h");
  assert.equal(hm(50), "50m");
});

test("only a clock time as the last word makes a reminder", () => {
  assert.equal(clock("Call the bank 15:00"), "15:00");
  assert.equal(clock("Call the bank 9:05 "), "09:05");
  assert.equal(clock("Call the bank 15:00-15:45"), "15:00", "a to-do with a length is said at its start");
  for (const no of ["15:00", "Call at 15:00 sharp", "Call 25:00", "Call 9:60", "Call 9:5", "Score 3-15:00", ""]) assert.equal(clock(no), "", no);
});
