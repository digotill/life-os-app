// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { examOf, need, paceLine } from "../src/lib/life/pace.ts";

test("the exam of a course is the next one that names its code or its name", () => {
  const c = { id: "abc107", name: "ABC107 · Algorithms" };
  const exams = [{ text: "Uni Exam: ABC107 resit", date: "2027-05-01" }, { text: "Algorithms Exam: Final", date: "2027-01-10" }, { text: "Algorithms Exam: Mock", date: "2026-12-01" }, { text: "COB1070 Exam: Final", date: "2026-12-24" }];
  assert.equal(examOf(c, exams, "2026-12-23").date, "2027-01-10");
  assert.equal(examOf(c, exams, "2027-02-01").date, "2027-05-01");
  assert.equal(examOf({ id: "lua", name: "Lua" }, [{ text: "Evaluation Exam: x", date: "2027-01-01" }], "2026-12-23"), undefined, "whole words only");
  const cpp = { id: "cpp", name: "C++" }, on = (text) => [{ text, date: "2027-01-01" }];
  assert.deepEqual([examOf(cpp, on("Biology Exam: Vitamin C"), "2026-12-23"), examOf({ id: "c", name: "C" }, on("C++ Exam: final"), "2026-12-23")], [undefined, undefined]);
  assert.ok(examOf(cpp, on("Exam: C++, part 2"), "2026-12-23"));
  assert.equal(examOf({ id: "x", name: "" }, exams, "2026-12-23"), undefined);
});

test("the lessons left are shared over the days, and a lesson read today counts for today", () => {
  assert.equal(need(10, 10, 5), 2);
  assert.equal(need(9, 10, 5), 1);
  assert.equal(need(8, 10, 5), 0);
  assert.equal(need(7, 10, 5), 0, "more than today needs");
  assert.equal(need(10, 10, 4), 3, "after a day without a lesson it counts again");
  assert.equal(need(3, 3, 30), 1);
  assert.equal(need(12, 10, 5), 3, "lessons that came today count too");
  assert.equal(need(5, 5, 0), 0);
});

test("the line says only what today needs", () => {
  assert.equal(paceLine(10, 10, 5), "2 lessons today.");
  assert.equal(paceLine(1, 1, 9), "1 lesson today.");
  assert.equal(paceLine(8, 10, 5), "Nothing left for today.");
  assert.equal(paceLine(30, 30, 1), "30 lessons today.");
  assert.equal(paceLine(0, 2, 5), "Every lesson is read.");
  assert.equal(paceLine(4, 4, 0), "The exam is today.");
});
