// Run: npm test.
process.env.TZ = "Europe/London";
import { test } from "node:test";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { tomorrowStarts, dueSoon, gymWeek, countdown, doing, bump, pageOf, left, nowNext, comingUp, firstCard } from "../src/lib/overview/brief.ts";

test("due soon keeps open dated items in range, soonest first", () => {
  const t = (text, date, done = false, goal = "") => ({ text, date, done, goal });
  const r = dueSoon(
    [t("Late", "2026-12-18"), t("Far", "2027-02-01"), t("Done", "2026-12-20", true), t("Step", "2026-12-21", false, "Project · Run"), t("Undated", null), t("Old", "2026-12-01")],
    [{ title: "Run a 10k", by: "2026-12-25" }],
    "2026-12-20");
  assert.deepEqual(r.map((d) => [d.text, d.days, d.href]), [["Late", -2, "/plan/todo"], ["Step", 1, "/plan/projects"], ["Run a 10k", 5, "/plan/projects"]]);
});

test("a day with two workouts shows both", () => {
  const w = gymWeek([{ date: "2026-12-16", routine: "Push" }, { date: "2026-12-16", routine: "" }, { date: "2026-12-17", routine: "" }], "2026-12-20");
  assert.deepEqual(w.slice(2, 4).map((d) => d.done), [["Push", "Free session"], ["Free session"]]);
  assert.deepEqual(w[4].done, []);
});

test("gym week runs Monday to Sunday", () => {
  const w = gymWeek([{ date: "2026-12-16", routine: "Push" }], "2026-12-20"); // a Sunday
  assert.equal(w[0].date, "2026-12-14");
  assert.deepEqual(w[2].done, ["Push"]);
  assert.ok(w[6].today && !w[6].past && w[5].past);
});

test("countdown words", () => {
  assert.equal(countdown(20_000), "now");
  assert.equal(countdown(25 * 60_000), "in 25 min");
  assert.equal(countdown(130 * 60_000), "in 2 h 10 min");
  assert.equal(countdown(120 * 60_000), "in 2 h");
  assert.equal(countdown(3 * 1440 * 60_000), "in 3 days");
});

test("the first card: what runs now, then the next one from 10 minutes before", () => {
  const ev = (id, start, end, all_day = false) => ({ id, start, end, all_day });
  const day = [ev("shift", "2026-12-22T22:00:00Z", "2026-12-23T06:00:00Z"), ev("bins", "2026-12-23", "2026-12-24", true), ev("work", "2026-12-23T09:00:00Z", "2026-12-23T12:00:00Z"), ev("call", "2026-12-23T10:00:00Z", "2026-12-23T10:30:00Z"), ev("lunch", "2026-12-23T13:00:00Z", "2026-12-23T14:00:00Z")];
  const at = (t, list = day) => { const r = nowNext(list, Date.parse(`2026-12-23T${t}:00Z`)); return r && `${r.on ? "now" : "next"} ${r.ev.id}`; };
  assert.deepEqual(["05:00", "07:00", "09:30", "09:50", "10:15", "10:30", "12:00", "13:59", "14:00"].map((t) => at(t)), ["now shift", "next work", "now work", "next call", "now call", "now work", "next lunch", "now lunch", "next bins"]);
  assert.equal(at("12:00", [ev("conf", "2026-12-22T09:00:00Z", "2026-12-24T14:00:00Z")]), "next conf"); // a long one never hides what comes in the day
  assert.equal(at("12:00", []), null);
  assert.deepEqual([30_000, 35 * 60_000, 5 * 36e5].map(left), ["ends now", "35 min left", "5 h left"]);
});

test("coming up: the day's hours before whole days, and long stretches last", () => {
  const ev = (id, start, end, all_day = false) => ({ id, start, end, all_day });
  const list = [ev("holidays", "2026-12-19", "2027-01-04", true), ev("guests", "2026-12-20", "2026-12-28", true), ev("bins", "2026-12-23", "2026-12-24", true), ev("shift", "2026-12-22T22:00:00Z", "2026-12-23T06:00:00Z"), ev("lunch", "2026-12-23T13:00:00Z", "2026-12-23T14:00:00Z"), ev("trip", "2026-12-24", "2026-12-26", true), ev("train", "2026-12-24T18:00:00Z", "2026-12-24T19:00:00Z")];
  const at = (t) => comingUp(list, Date.parse(t)).map((e) => e.id).join(" ");
  assert.equal(at("2026-12-23T05:00:00Z"), "shift lunch bins train trip guests holidays");
  assert.equal(at("2026-12-23T20:00:00Z"), "bins train trip guests holidays");
});

test("the doing line says only what is known", () => {
  assert.equal(doing({ weekPct: null, focus: 0, gymWeek: 0 }), "");
  assert.equal(doing({ weekPct: 72, focus: 200, gymWeek: 1 }), "Habits 72% this week, 3h 20m of focus, 1 workout.");
});

test("Overview shows no streak", () => {
  for (const f of ["lib/overview/More.svelte", "lib/overview/brief.ts", "lib/overview/overview.ts", "routes/+page.svelte"]) assert.doesNotMatch(readFileSync(new URL(`../src/${f}`, import.meta.url), "utf8"), /_streak|gymStreak|} \w+ (days|weeks) in a row/, f);
});

test("visits count per page", () => {
  const hrefs = ["/", "/overview/habits", "/plan/projects", "/plan/focus"];
  assert.equal(pageOf("/overview/habits/x", hrefs), "/overview/habits");
  assert.equal(pageOf("/", hrefs), null);
  assert.equal(pageOf("/settings", hrefs), null);
  let v = {};
  for (const p of ["/overview/habits", "/plan/focus", "/overview/habits", "/settings", "/"]) v = bump(v, p, hrefs);
  assert.deepEqual(v, { "/overview/habits": 2, "/plan/focus": 1 });
});

test("in the evening the first card is about tomorrow, once today is over", () => {
  const e = (id, start, end, all_day = false) => ({ id, start, end, all_day }), at = (h) => Date.parse(`2026-12-28T${h}:00`);
  const list = [e("dinner", "2026-12-28T19:00:00", "2026-12-28T21:00:00"), e("today", "2026-12-28", "2026-12-29", true), e("whole", "2026-12-29", "2026-12-30", true), e("late", "2026-12-29T14:00:00", "2026-12-29T15:00:00"), e("early", "2026-12-29T09:00:00", "2026-12-29T10:00:00")];
  assert.equal(tomorrowStarts(list, at("20:30")), null, "dinner still goes on");
  assert.deepEqual(tomorrowStarts(list, at("21:30")).map((x) => x.id), ["early", "late", "whole"]);
  assert.deepEqual(tomorrowStarts([], at("21:30")), []);
});

test("the first card and its small lines name each event once, also in the evening", () => {
  const ev = (id, start, end, all_day = false) => ({ id, start, end, all_day });
  const list = [ev("call", "2026-12-23T20:30:00Z", "2026-12-23T21:00:00Z"), ev("bins", "2026-12-23", "2026-12-24", true), ev("run", "2026-12-24T07:00:00Z", "2026-12-24T08:00:00Z")];
  const at = (t, night, l = list) => { const c = firstCard(l, Date.parse(`2026-12-23T${t}:00Z`), night); return [c.next && c.next.length, c.pick?.ev.id, ...c.rest.map((e) => e.id)]; };
  assert.deepEqual(at("19:00", false), [null, "call", "bins", "run"]);
  assert.deepEqual(at("20:15", true), [null, "call", "bins", "run"]); // something of today still comes
  assert.deepEqual(at("21:30", true), [1, "run"]);
  assert.deepEqual(at("21:30", true, list.slice(0, 2)), [0, undefined]);
});
