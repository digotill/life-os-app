import { test } from "node:test";
import assert from "node:assert/strict";
import { likely, PLAN, same } from "../src/lib/mind/jarvis-start.ts";

const at = (s) => new Date(s); // 2026-12-21 is a Monday
const full = { due: 2, open: 9, events: 3, tomorrow: 2, food: true, buy: 5, habits: 3, birthday: 4, money: true, journal: 4, own: "When did I last see Sam?" };
const all = { calendar: true, plan: true };
const on = (time, more = {}, may = all, asked = []) => likely({ now: at(time), ...full, ...more }, may, asked);

test("they fit the hour", () => {
  assert.deepEqual(on("2026-12-23T08:10").slice(0, 2), ["What is on today?", PLAN]);
  assert.equal(on("2026-12-23T18:00")[0], "What should I eat tonight?");
  assert.ok(on("2026-12-23T21:00").includes("What is on tomorrow?") && on("2026-12-23T21:00").includes("Which habits are left today?"));
  for (const late of ["2026-12-23T21:00", "2026-12-23T02:00"]) assert.ok(!on(late).includes(PLAN) && !on(late).includes("What is on today?"), late);
  assert.ok(!on("2026-12-23T08:10").includes("What should I eat tonight?"));
});

test("they fit the day", () => {
  const week = "What did I do this week?", last = "What did I do last week?";
  assert.ok(on("2026-12-27T19:00").includes(week) && on("2026-12-26T19:00").includes(week));
  assert.ok(!on("2026-12-22T19:00").includes(week));
  assert.ok(likely({ now: at("2026-12-21T09:00") }, all).includes(last));
  assert.ok(on("2026-12-30T13:00", { due: 0, events: 0, birthday: undefined }).includes("How much did I spend this month?"));
  assert.ok(on("2026-12-26T10:00").includes("What do I need to buy?"));
});

test("nothing is offered that has no answer", () => {
  const bare = likely({ now: at("2026-12-23T18:00") }, all); // nothing could be read
  assert.ok(!bare.includes("What should I eat tonight?") && !bare.includes(PLAN) && !bare.includes("What is open on my to-do list?") && !bare.includes("Whose birthday is next?"));
  assert.ok(!on("2026-12-23T08:00", { events: 0, due: 0 }).includes("What is on today?"));
  assert.ok(!on("2026-12-23T21:00", { tomorrow: 0 }).includes("What is on tomorrow?"));
  // On a phone, before the laptop said yes to the calendar and the plan.
  const shut = on("2026-12-23T08:10", {}, { calendar: false, plan: false }, [0, 1, 2, 3].map((d) => ({ q: "When am I free tomorrow?", at: +at("2026-12-19T08:00") + d * 864e5 })));
  assert.ok(!shut.includes("What is on today?") && !shut.includes(PLAN) && !shut.some((q) => /free/.test(q)), shut.join());
});

test("four at most, each once, at every hour of a week", () => {
  for (let h = 0; h < 7 * 24; h++) for (const f of [full, {}]) {
    const l = likely({ now: new Date(2026, 11, 21, h), ...f }, all);
    assert.ok(l.length <= 4 && new Set(l).size === l.length && (f !== full || l.length === 4), `${h}: ${l}`);
    assert.ok(l.every((q) => q.length <= 48 && !/^(add|change|remember)/i.test(q)));
  }
});

test("what he asks often comes, at its time of the day", () => {
  const each = (q, hour, days = 4) => Array.from({ length: days }, (_, d) => ({ q, at: +new Date(2026, 11, 22 - d, hour) }));
  const gym = "Which day is the gym?";
  assert.ok(on("2026-12-23T08:10", {}, all, each(gym, 8)).includes(gym));
  assert.ok(!on("2026-12-23T18:10", {}, all, each(gym, 8, 2)).includes(gym), "in the morning only");
  assert.ok(!on("2026-12-23T08:10", {}, all, each(gym, 8, 1)).includes(gym), "once is no habit");
  assert.ok(!on("2026-12-23T08:10", {}, all, [0, 1, 2, 3].map((n) => ({ q: gym, at: +new Date(2026, 11, 22, 8, n) }))).includes(gym), "four times on one day is one day");
  assert.ok(!on("2026-12-23T08:10", {}, all, each(gym, 8).map((a) => ({ ...a, at: a.at - 80 * 864e5 }))).includes(gym), "long ago");
  // The same words in another shape lift the one that is there, and do not come twice.
  const eat = on("2026-12-23T12:30", {}, all, each("what should i eat tonight", 12, 6));
  assert.equal(eat[0], "What should I eat tonight?");
  assert.equal(eat.filter((q) => same(q) === "what should i eat tonight").length, 1);
});

test("a press never adds, and never asks about a day that is over", () => {
  const each = (q) => [1, 2, 3, 4, 5].map((d) => ({ q, at: +new Date(2026, 11, 23 - d, 8) }));
  for (const q of ["Add milk to my groceries", "Can you add milk?", "What was on 12 December?", "Do this\nand that?", "What " + "very ".repeat(12) + "long?", "Remember that I like tea"]) {
    assert.ok(!likely({ now: at("2026-12-23T08:10") }, all, each(q)).includes(q), q);
  }
  assert.ok(likely({ now: at("2026-12-23T08:10") }, all, each("O que fiz ontem")).includes("O que fiz ontem"));
});
