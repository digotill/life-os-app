// Dates that come near: the words for them, and which show in Due soon, the bell and the calendar. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { apart, inWords, nearDue, nearEvents, nearNow, nearText, once } from "../src/lib/near-logic.ts";
import { dueSoon, dueWord } from "../src/lib/overview/brief.ts";
import { items, onPill } from "../src/lib/shell/bell-logic.ts";

const paper = (name, date, from) => ({ kind: "paper", name, date, from });
const T = "2026-12-23";

test("a day in words, rounded down, on both sides of today", () => {
  const say = (d) => inWords(d, T);
  assert.deepEqual([T, "2026-12-24", "2026-12-22", "2027-01-05", "2027-01-06", "2027-02-22", "2027-02-23", "2027-05-23", "2028-12-22", "2028-12-23"].map(say),
    ["today", "tomorrow", "yesterday", "in 13 days", "in 2 weeks", "in 8 weeks", "in 2 months", "in 5 months", "in 23 months", "in 2 years"]);
  assert.deepEqual(["2026-12-10", "2026-12-02", "2026-10-20", "2023-01-01"].map(say), ["13 days ago", "3 weeks ago", "2 months ago", "3 years ago"]);
});

test("29 February is a day like any other", () => {
  assert.equal(inWords("2028-02-29", "2027-02-28"), "in 12 months");
  assert.equal(inWords("2028-02-29", "2028-03-01"), "yesterday");
  assert.deepEqual(apart("2028-02-29", "2029-02-28"), { n: 11, unit: "months" });
});

test("due soon: the last week, three days after, and the first week of a reminder", () => {
  const all = [paper("Old", "2026-12-19", "2026-09-19"), paper("Just ended", "2026-12-20", "2026-09-20"), paper("Visa", "2026-12-30", "2026-12-16"), paper("Passport", "2027-09-20", "2026-12-20"), paper("Known", "2027-05-01", "2026-12-01"), paper("Far", "2030-01-01", "2029-10-01")];
  assert.deepEqual(nearDue(all, T, 7).map((n) => n.name), ["Just ended", "Visa", "Passport"]);
  const task = (text, date) => ({ text, date, done: false, goal: "" });
  const full = dueSoon([1, 2, 3, 4, 5].map((n) => task(`T${n}`, `2026-12-2${n + 3}`)), [], T, 7, 5, all);
  assert.deepEqual(full.map((d) => d.text), ["Just ended ended", "T1", "T2", "T3", "Passport ends"]); // a new reminder has a place in a full week
  assert.deepEqual([dueWord(full[4], T), dueWord(full[1], T), full[4].href, full[4].tag], ["in 8 months", "Tomorrow", "/plan/documents", "Paper"]);
});

test("two papers that say the same are one line, so no list has the same key twice", () => {
  const two = [paper("Visa", "2026-12-24", "2026-12-10"), paper("Visa", "2026-12-24", "2026-12-10")];
  assert.equal(once(two).length, 1);
  assert.equal(dueSoon([], [], T, 7, 5, two).length, 1);
  assert.equal(new Set(nearEvents(two).map((e) => e.id)).size, nearEvents(two).length);
});

test("the bell: a line put away comes back two weeks before the day, and once it has passed", () => {
  const p = [paper("Visa", "2027-03-20", "2026-12-20")], stage = (today) => nearNow(p, today).map((n) => n.stage)[0];
  assert.deepEqual(["2026-12-19", "2026-12-20", "2027-03-05", "2027-03-06", "2027-03-20", "2027-03-21", "2027-04-19", "2027-04-20"].map(stage), [undefined, "early", "early", "close", "close", "past", "past", undefined]);
  const now = { now: new Date(2026, 11, 23, 9), today: T, events: [], journalToday: true, habitsLeft: [], births: [], backup: null, backupKnown: false, off: () => false };
  const [one] = items({ ...now, dates: p });
  assert.deepEqual([one.kind, one.title, one.sub, one.href], ["dates", "Visa ends", "In 2 months", "/plan/documents"]);
  assert.deepEqual(items({ ...now, dates: p, off: (h) => h === "/plan/documents" }), []);
  assert.ok(onPill(one.key, {}) && !onPill(one.key, { todo: false })); // the pill says it at 9, with the to-dos
});

test("the calendar: the last day, and the day its reminder starts", () => {
  const e = nearEvents([paper("Passport, Canada", "2027-05-14", "2026-08-14")]);
  assert.deepEqual(e.map((x) => [x.calendar_id, x.title, x.start, x.end]), [
    ["papers", "Passport, Canada ends", "2027-05-14", "2027-05-15"], ["papers", "Passport, Canada ends in 9 months", "2026-08-14", "2026-08-15"],
  ]);
  assert.equal(nearText(paper("Visa", "2026-12-20", ""), T), "Visa ended");
});
