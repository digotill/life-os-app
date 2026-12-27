// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { climb, setsOf, setsText, setText, liftAt, dropSet, before, typedKg, typedReps, fillWorkout, keptDate, liftsOf, numberOf, target, yearToo } from "../src/lib/gym/live.ts";

const lift = (...done) => ({ sets: done.map((d) => ({ done: d })) });

test("sets in a few words, and how a lift grew", () => {
  const s = (kg, reps) => ({ kg, reps });
  assert.deepEqual([setText(s(82.5, 5)), setText(s(0, 12))], ["82.5 kg × 5", "bw × 12"]);
  assert.deepEqual([[s(70, 8), s(70, 8), s(70, 8)], [s(0, 12), s(0, 12)], [s(40, 10), s(60, 9)], [s(0, 9), s(0, 8)], []].map(setsText), ["3 × 8, 70 kg", "2 × 12", "2 sets, up to 60 kg", "2 sets", ""]);
  const all = [[s(0, 5)], [], [s(60, 30), s(30, 30)]].map((sets, i) => ({ exercises: [{ name: i ? "dip" : "Dip", sets }] }));
  assert.deepEqual(climb(all, "Dip"), [5, 120]);
  assert.deepEqual(climb(all, "Dip", 1), [120]);
  const twice = { exercises: [{ name: "Dip", sets: [s(100, 3)] }, { name: "Row", sets: [s(50, 5)] }, { name: "dip ", sets: [s(110, 8), s(60, 12)] }] };
  assert.deepEqual(setsOf(twice, "Dip").map((x) => x.kg), [100, 110, 60]); // a lift that stands twice has all its sets
});

test("a phone shows the first lift with a set left", () => {
  assert.equal(liftAt([lift(true), lift(true, false), lift(false)]), 1);
  assert.equal(liftAt([lift(true), lift(true)]), 1);
  assert.equal(liftAt([]), 0);
});

test("the picked lift stays, and stays inside the list", () => {
  assert.equal(liftAt([lift(true), lift(false)], 0), 0);
  assert.equal(liftAt([lift(false)], 4), 0);
});

test("last time and records look at the workouts before this one, also of the same day", () => {
  const all = [{ date: "2026-12-16", n: 0 }, { date: "2026-12-18", n: 0 }, { date: "2026-12-18", n: 1 }, { date: "2026-12-20", n: 0 }];
  const at = (date, n) => before(all, date, n).length;
  assert.deepEqual([at("2026-12-18", 0), at("2026-12-18", 1), at("2026-12-18"), at("2026-12-20", 0)], [1, 2, 3, 3]);
});

test("a workout that an older version left open is the saved one it goes on with", () => {
  const w = (routine, sets, more = {}) => ({ date: "2026-12-18", routine, exercises: [{ name: "Squat", sets }], ...more });
  const a = { kg: 60, reps: 8 }, b = { kg: 70, reps: 5 };
  const all = [w("Push", [a, a], { n: 0 }), w("Legs", [a, a], { n: 1 })];
  const on = (sets) => sets.map((s) => ({ ...s, done: true }));
  assert.equal(numberOf(w("legs", on([a, a, b])), all), 1);
  assert.equal(numberOf(w("Legs", [...on([a]), { ...a, done: false }]), all), undefined, "a set of the saved one is missing, so it is another workout");
  assert.equal(numberOf(w("Legs", on([a, a]), { date: "2026-12-19" }), all), undefined);
  assert.equal(numberOf(w("Legs", on([a, a]), { n: null }), all), null, "a new one says that it is new");
  assert.equal(numberOf(w("Legs", on([b]), { n: 1 }), all), 1);
});

test("taking off a set never takes a ticked one", () => {
  const sets = [{ done: true }, { done: false }, { done: true }];
  dropSet(sets);
  assert.deepEqual(sets, [{ done: true }, { done: true }]);
  dropSet(sets);
  assert.equal(sets.length, 2);
});

test("a typed weight takes a comma, and what is no weight keeps the old one", () => {
  for (const [t, kg] of [["62,5", 62.5], ["62.5 kg", 62.5], [" 7 ", 7], [".5", 0.5], ["0", 0], ["12.345", 12.35], ["999", 999]]) assert.equal(typedKg(t, 40), kg, t);
  for (const t of ["", "-20", "abc", "6000", "1e3", "1,2,3", "kg"]) assert.equal(typedKg(t, 40), 40, t);
});

test("typed reps are whole, 1 to 100", () => {
  for (const [t, n] of [["8", 8], ["100", 100], ["0", 5], ["101", 5], ["", 5], ["8,5", 5]]) assert.equal(typedReps(t, 5), n, t);
});

test("a lift that stands twice keeps the saved sets of each", () => {
  const s = (kg, reps) => ({ kg, reps }), p = (name, ...sets) => ({ name, sets });
  const { plan, more } = fillWorkout([p("Bench", s(100, 3), s(100, 3)), p("Row", s(50, 8)), p("bench ", s(60, 12))], [p("Bench", s(100, 3)), p("Bench", s(60, 12), s(60, 11)), p("Curl", s(12, 10))]);
  const show = (e) => `${e.name.trim()} ${e.sets.map((x) => `${x.kg}x${x.reps}${x.done ? "*" : ""}`).join(" ")}`;
  assert.deepEqual(plan.map(show), ["Bench 100x3* 100x3", "Row 50x8", "bench 60x12* 60x11*"]);
  assert.deepEqual(more.map(show), ["Curl 12x10*"]);
});

test("a workout that was only opened moves to today, one with a ticked set stays", () => {
  const d = (done, n) => ({ date: "2026-12-20", n, exercises: [{ sets: [{ done }] }] });
  assert.equal(keptDate(d(false, null), "2026-12-23"), "2026-12-23", "as the page starts one");
  assert.deepEqual([keptDate(d(false), "2026-12-23"), keptDate(d(true), "2026-12-23"), keptDate(d(false, 0), "2026-12-23")], ["2026-12-23", "2026-12-20", "2026-12-20"]);
});

test("lifts have their best set and how many sessions had them", () => {
  const all = [{ exercises: [{ name: "Bench", sets: [{ kg: 50, reps: 8 }] }, { name: "Bench", sets: [{ kg: 60, reps: 5 }] }] }, { exercises: [{ name: "bench", sets: [{ kg: 55, reps: 5 }] }, { name: "Row", sets: [] }, { name: "Dip", sets: [{ kg: 0, reps: 9 }, { kg: 0, reps: 12 }] }] }];
  assert.deepEqual(liftsOf(all), [{ name: "bench", best: { kg: 60, reps: 5 }, n: 2 }, { name: "Dip", best: { kg: 0, reps: 12 }, n: 1 }]);
});

test("a routine's target: each set, or sets x reps", () => {
  const show = (t) => target(t).sets.map((s) => `${s.kg}x${s.reps}`).join(" ");
  assert.equal(show("40kg x 10, 62,5kg x 8, bw x 12"), "40x10 62.5x8 0x12");
  assert.equal(show("62,5 kg × 8, 62,5 kg × 8"), "62.5x8 62.5x8");
  assert.equal(show("40 x 10"), "40x10");
  assert.equal(show("3x8"), "0x8 0x8 0x8");
  assert.equal(show("40kg x 10,60kg x 9"), "40x10 60x9");
  assert.equal(show(""), "0x8 0x8 0x8");
  assert.equal(target("3x8, superset").superset, true);
});

test("a target keeps its weight and says what it cannot read", () => {
  const show = (t) => { const g = target(t); return `${g.sets.map((s) => `${s.kg}x${s.reps}`).join(" ")}${g.say ? ` | ${g.say}` : ""}`; };
  for (const [t, is] of [
    ["3x8 70kg", "70x8 70x8 70x8"], ["80kg 5x5", "80x5 80x5 80x5 80x5 80x5"], ["2x8, 70kg", "70x8 70x8"], ["2 x 5 @ 62,5 kg", "62.5x5 62.5x5"], ["2 sets of 8", "0x8 0x8"], ["2 x 70kg x 8", "70x8 70x8"],
    ["2x8-12", "0x8 0x8 | 2x8-12"], ["to failure", "0x8 0x8 0x8 | to failure"], ["40kg x 10, 60kg x fail", "40x10 60x10 | 40kg x 10, 60kg x fail"], ["2x8 each side", "0x8 0x8 | 2x8 each side"], ["100kg", "100x8 100x8 100x8"], ["bw x 10, bw x 10", "0x10 0x10"], ["12 reps", "0x12"],
  ]) assert.equal(show(t), is, t);
});

test("a day of a year ago says its year", () => {
  const o = { day: "numeric", month: "short" };
  assert.deepEqual([yearToo("2026-12-23", "2027-01-02", o), yearToo("2025-12-28", "2026-12-27", { ...o, weekday: "short" })], [o, { ...o, weekday: undefined, year: "numeric" }]);
});
