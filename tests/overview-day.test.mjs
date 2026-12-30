import test from "node:test";
import assert from "node:assert/strict";
import { did, leftFrom, moved, movedTimes, noteTick, stillOpen, visit } from "../src/lib/overview/day-logic.ts";

const T = (text, done = false, date = null) => ({ text, done, date });
const D = "2026-12-23";

test("yesterday's open lines are asked about once, and not when they are here already", () => {
  const was = [T("Report"), T("Run", true), T("Call Mum"), T("Lamp"), T(" ")];
  assert.deepEqual(leftFrom(was, [T("call mum")], ["LAMP"]), ["Report"]);
  assert.deepEqual(leftFrom([], [], []), []);
});

test("three days away offers a fresh start, on that day only", () => {
  assert.deepEqual(visit({ last: "", back: "" }, D), { last: D, back: "" }, "the first visit ever");
  assert.equal(visit({ last: "2026-12-21", back: "" }, D).back, "");
  const back = visit({ last: "2026-12-20", back: "" }, D);
  assert.equal(back.back, D);
  assert.equal(visit(back, D).back, D, "a second look on that day");
  assert.notEqual(visit(back, "2026-12-24").back, "2026-12-24");
});

test("a to-do counts each time it goes to a later day", () => {
  let m = {};
  for (const [from, to] of [["2026-12-20", "2026-12-21"], ["2026-12-21", "2026-12-22"], ["2026-12-22", D]]) m = moved(m, T("Fix the lamp", false, from), "Fix the lamp", to);
  assert.equal(movedTimes(m, "fix the lamp"), 3);
  const words = moved(m, T("Fix the lamp", false, D), "Buy a bulb", D);
  assert.deepEqual([movedTimes(words, "Fix the lamp"), movedTimes(words, "Buy a bulb")], [0, 3], "new words keep the count");
  assert.equal(movedTimes(moved(m, T("Fix the lamp", false, D), "Fix the lamp", ""), "Fix the lamp"), 0, "Someday ends it");
  assert.equal(movedTimes(moved(m, T("Fix the lamp", false, D), "Fix the lamp", "2026-12-20"), "Fix the lamp"), 0, "earlier ends it");
  assert.deepEqual(moved({}, T("New", false, null), "New", D), {}, "a first date is no move");
});

test("what was done today, each thing once", () => {
  const ticked = noteTick(noteTick(noteTick(null, D, "Old thing", true), D, "Lamp", true), D, "lamp", false);
  assert.deepEqual(ticked, { date: D, texts: ["Old thing"] });
  assert.deepEqual(noteTick(ticked, "2026-12-24", "New", true).texts, ["New"], "a new day starts empty");
  const o = {
    today: D, top: [T("Report", true), T("Call Mum")], tasks: [T("report", true, D), T("Post card", true, D), T("Later", true, "2026-12-22")], ticked, habits: ["Stretch"],
    gym: [{ date: D, routine: "Push" }, { date: "2026-12-22", routine: "Legs" }], jobs: [{ name: "Vacuum", last: D }, { name: "Oven", last: null }],
    focus: [{ date: D, minutes: 25, what: "Report" }, { date: D, minutes: 45, what: "Report" }, { date: D, minutes: 10, what: "" }],
  };
  assert.deepEqual(did(o), ["Report", "Post card", "Old thing", "Gym: Push", "Vacuum", "1h 10m on Report", "10m of focus", "Stretch"]);
  assert.deepEqual(did({ ...o, ticked: { date: D, texts: ["Call Mum"] } }).includes("Call Mum"), false, "ticked, then open again on another page");
  assert.deepEqual(did({ ...o, ticked: { date: "2026-12-22", texts: ["Yesterday"] } }).includes("Yesterday"), false);
});

test("still open: each thing once, a tick a moment ago stays in its place", () => {
  const t = (text, date, done = false) => ({ text, date, done, key: text });
  const o = { today: "2026-12-28", top: [{ text: "Call Mum", done: false }, { text: "Run", done: true }], tasks: [t("call mum", "2026-12-28"), t("Post", "2026-12-28"), t("Old", "2026-12-20"), t("Someday", null)], habits: ["Stretch", "Read"], ticked: ["read"], keep: [] };
  assert.deepEqual(stillOpen(o).map((x) => x.kind + " " + x.text), ["top Call Mum", "todo Post", "habit Stretch"]);
  assert.deepEqual(stillOpen({ ...o, keep: ["Read"] }).map((x) => x.text), ["Call Mum", "Post", "Stretch", "Read"]);
});
