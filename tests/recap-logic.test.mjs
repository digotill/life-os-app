import { test } from "node:test";
import assert from "node:assert/strict";
process.env.TZ = "Europe/London";
const { facts, split, nextEvents, nextRange, weekPhoto, recapSunday, recapOpen, mostOn, beside, names } = await import("../src/lib/mind/recap-logic.ts");

const none = () => ({ sessions: [], ticks: {}, todos: [], tops: [], steps: [], focus: [], journal: [], txs: [], watched: [], read: [], played: [], people: [] });
const by = (l) => Object.fromEntries(l.map((f) => [f.key, f.value]));

test("an empty week has nothing to show", () => {
  assert.deepEqual(facts(none(), "2026-12-20"), []);
  assert.deepEqual(split([]), { big: [], small: [] });
  assert.equal(weekPhoto([], "2026-12-20"), null);
});

test("a week over New Year counts both years, and nothing outside it", () => {
  const d = none();
  d.sessions = [{ date: "2026-12-27" }, { date: "2026-12-28" }, { date: "2027-01-03" }, { date: "2027-01-04" }];
  d.ticks = { "2026-12-31": ["a", "b"], "2027-01-01": ["a"], "2027-01-04": ["a"] };
  d.todos = [{ text: "Call Mum", done: true, date: "2026-12-30" }, { text: "Open", done: false, date: "2026-12-30" }];
  d.tops = [{ text: "call mum", done: true }, { text: "Post", done: true }];
  d.txs = [{ date: "2026-12-31", amount: 100, cat: "Income" }, { date: "2027-01-02", amount: -30, cat: "Groceries" }, { date: "2027-01-05", amount: -9, cat: "" }];
  d.watched = [{ tag: "movie", date: "2027-01-01" }, { tag: "anime", date: "2026-12-29" }, { tag: "movie", date: null }];
  const f = facts(d, "2027-01-03");
  assert.deepEqual(by(f), { workouts: "2", habits: "3", todos: "2", films: "1", shows: "1", in: "£100", out: "£30" });
  const { big, small } = split(f);
  assert.equal(big.length, 3);
  assert.ok(big.every((x) => x.key !== "in" && x.key !== "out"));
  assert.equal(big.length + small.length, f.length);
});

test("a tick counts on the day it was made, not on the day it was planned for", () => {
  const d = none();
  d.todos = [{ text: "Post the letter", done: true, date: null }, { text: "Early bird", done: true, date: "2026-12-17" }, { text: "Old way", done: true, date: "2026-12-19" }];
  d.steps = [{ text: "Run 5 km", done: true, date: null }];
  d.logs = [{ date: "2026-12-10", done: ["Early bird"] }, { date: "2026-12-16", done: ["Post the letter", "run 5 km"] }, { date: "2026-12-17", done: [] }];
  assert.deepEqual(by(facts(d, "2026-12-20")), { todos: "2", steps: "1" });
  assert.equal(facts(d, "2026-12-20").find((f) => f.key === "todos").line, "Old way and Post the letter");
});

test("under each number stands a fact, never praise", () => {
  assert.equal(mostOn(["2026-12-15", "2026-12-15", "2026-12-16"]), "Most on Tuesday");
  assert.equal(mostOn(["2026-12-15", "2026-12-15"]), "All on Tuesday");
  assert.equal(mostOn(["2026-12-15", "2026-12-16"]), "", "two days are level");
  assert.deepEqual([beside(2, 4), beside(4, 2), beside(3, 3), beside(3, 0)], ["2 fewer than the week before", "2 more than the week before", "As many as the week before", "None the week before"]);
  assert.deepEqual([names(["Sam"]), names(["Sam", "Mum"]), names(["Sam", "Mum", "Ana", "Leo", "Sam"]), names([" ", undefined])], ["Sam", "Sam and Mum", "Sam, Mum and 2 more", ""]);
  const d = none();
  d.sessions = [{ date: "2026-12-08" }, { date: "2026-12-09" }, { date: "2026-12-15" }];
  d.focus = [{ date: "2026-12-09", minutes: 100 }, { date: "2026-12-15", minutes: 60 }];
  d.journal = [{ date: "2026-12-14", words: 20 }, { date: "2026-12-16", words: 30 }];
  d.tops = [{ text: "Post", done: true, date: "2026-12-17" }];
  d.people = [{ name: "Sam", seen: "2026-12-15" }, { name: "Mum", seen: "2026-12-16" }];
  d.watched = [{ tag: "movie", date: "2026-12-18", title: "Paper Moon" }];
  assert.deepEqual(Object.fromEntries(facts(d, "2026-12-20").map((f) => [f.key, f.line])), { workouts: "1 fewer than the week before", focus: "40m less than the week before", words: "On 2 of 7 days", todos: "All on Thursday", people: "Sam and Mum", films: "Paper Moon" });
});

test("a week with a clock change keeps all seven days", () => {
  // The clocks go forward on Sunday 28 March 2027.
  assert.deepEqual(nextRange("2027-03-28"), { from: "2027-03-28T23:00:00.000Z", to: "2027-04-04T23:00:00.000Z" });
  const ev = (title, start, end, all_day = false) => ({ title, start, end, all_day });
  const l = nextEvents([ev("late", "2027-03-28T22:30:00Z", "2027-03-28T23:30:00Z"), ev("first", "2027-03-28T23:30:00Z", "2027-03-29T00:30:00Z"), ev("day", "2027-03-29", "2027-03-30", true), ev("after", "2027-04-04T23:30:00Z", "2027-04-05T00:00:00Z")], "2027-03-28");
  assert.deepEqual(l.map((e) => e.title), ["day", "first"]);
  const at = (s) => ({ mtime: new Date(s).getTime(), thumb: "t" });
  assert.equal(weekPhoto([at("2027-03-21T23:59:00"), at("2027-03-22T00:01:00"), at("2027-03-29T00:01:00")], "2027-03-28").mtime, at("2027-03-22T00:01:00").mtime);
  const d = none();
  d.focus = [{ date: "2027-03-22", minutes: 30 }, { date: "2027-03-28", minutes: 40 }, { date: "2027-03-29", minutes: 5 }];
  assert.deepEqual(by(facts(d, "2027-03-28")), { focus: "1h 10m" });
});

test("last week stays open until Monday noon, the link from Saturday evening", () => {
  const at = (s) => new Date(s);
  assert.equal(recapSunday(at("2026-12-21T11:59")), "2026-12-20");
  assert.equal(recapSunday(at("2026-12-21T12:00")), "2026-12-27");
  assert.equal(recapSunday(at("2026-12-20T23:00")), "2026-12-20");
  assert.deepEqual(["2026-12-19T17:59", "2026-12-19T18:00", "2026-12-20T09:00", "2026-12-21T11:59", "2026-12-21T12:00", "2026-12-23T20:00"].map((s) => recapOpen(at(s))), [false, true, true, true, false, false]);
});

test("next week keeps every birthday beside the first events", () => {
  const ev = (title, day) => ({ title, start: day, end: day, all_day: true });
  const got = nextEvents([ev("a", "2026-12-28"), ev("b", "2026-12-28"), ev("c", "2026-12-29"), ev("d", "2026-12-30"), ev("*Ana", "2027-01-02")], "2026-12-27");
  assert.deepEqual(got.map((e) => e.title), ["a", "b", "c", "*Ana"]);
});
