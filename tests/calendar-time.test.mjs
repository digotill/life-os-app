// Run: npm test. The user is in Europe/London, so the clock-change cases use it.
process.env.TZ = "Europe/London";

import { test } from "node:test";
import assert from "node:assert/strict";
import { onto, once, snap, minutesInDay, atMinutes, weekRange, parseTime, shift, lanes, toHHMM, parseClock, duration, nextFree, quickParse, ymd, daysBetween, monthRange, step, timedOn, timesOn, isLong, perDay, dayKept, daysFor, endAt, allDayOn, barsIn, mark, tone, runs, daysOf, spanLabel, runWhen, addMonths, dayCount, longThings, dragged, labelled, drawnLanes, greeting, beside, changes, MIN_EV_TOUCH } from "../src/lib/calendar-time.ts";

test("the greeting follows the hour", () => {
  assert.deepEqual([0, 3, 4, 11, 12, 17, 18, 23].map(greeting), ["Good night", "Good night", "Good morning", "Good morning", "Good afternoon", "Good afternoon", "Good evening", "Good evening"]);
});

test("time zone is London", () => {
  assert.equal(new Date("2026-07-01T12:00:00Z").getHours(), 13);
  assert.equal(new Date("2026-12-01T12:00:00Z").getHours(), 12);
});

test("drag snaps to 15 minutes", () => {
  assert.equal(snap(7), 0);
  assert.equal(snap(8), 15);
  assert.equal(snap(-22), -15);
  assert.equal(snap(52), 45);
});

test("times with a zone land on the right wall-clock minute", () => {
  const day = new Date(2026, 6, 1);
  assert.equal(minutesInDay(new Date("2026-07-01T08:00:00Z"), day), 9 * 60); // BST
  assert.equal(minutesInDay(new Date("2026-12-17T09:00:00+00:00"), new Date(2026, 11, 17)), 9 * 60); // GMT
  assert.equal(minutesInDay(new Date("2026-07-02T00:30:00+01:00"), day), 1440 + 30); // next day
});

test("clock-change days keep wall-clock positions", () => {
  const spring = new Date(2026, 2, 29); // clocks go forward at 01:00
  assert.equal(minutesInDay(new Date("2026-03-29T08:00:00Z"), spring), 9 * 60);
  const autumn = new Date(2026, 9, 25); // clocks go back at 02:00
  assert.equal(minutesInDay(new Date("2026-10-25T09:00:00Z"), autumn), 9 * 60);
  // Dragging 09:00 to 10:15 on spring day gives 10:15 BST.
  assert.equal(atMinutes(spring, 10 * 60 + 15).toISOString(), "2026-03-29T09:15:00.000Z");
});

test("moves keep the length and stay in the day", () => {
  assert.deepEqual(shift(540, 600, 75, false), [615, 675]);
  assert.deepEqual(shift(30, 90, -60, false), [0, 60]);
  assert.deepEqual(shift(1380, 1430, 60, false), [1390, 1440]);
});

test("resize keeps at least 15 minutes", () => {
  assert.deepEqual(shift(540, 600, 30, true), [540, 630]);
  assert.deepEqual(shift(540, 600, -90, true), [540, 555]);
});

test("week runs Monday to Monday", () => {
  const [from, to] = weekRange(new Date(2026, 11, 20, 15)); // a Sunday
  assert.equal(from.getDate(), 14);
  assert.equal(to.getDate(), 21);
  assert.equal(from.getHours(), 0);
});

test("all-day dates are local, not UTC", () => {
  const d = parseTime("2026-07-01", true);
  assert.deepEqual([d.getDate(), d.getHours()], [1, 0]);
});

test("overlapping events get side-by-side lanes", () => {
  const out = lanes([
    { id: "a", s: 540, e: 630 },
    { id: "b", s: 600, e: 660 },
    { id: "c", s: 640, e: 700 },
    { id: "d", s: 800, e: 860 },
  ]);
  const by = Object.fromEntries(out.map((x) => [x.id, [x.col, x.cols]]));
  assert.deepEqual(by, { a: [0, 2], b: [1, 2], c: [0, 2], d: [0, 1] });
});

test("minutes as a time", () => {
  assert.equal(toHHMM(585), "09:45");
});

test("typed clock times", () => {
  const cases = { "18:30": 1110, "1830": 1110, "930": 570, "18": 1080, "6pm": 1080, "6.30pm": 1110, "12am": 0, "12pm": 720, "24:00": 1440, "7 a.m.": 420 };
  for (const [text, min] of Object.entries(cases)) assert.equal(parseClock(text), min, text);
  for (const bad of ["", "25", "18:75", "13pm", "noon"]) assert.equal(parseClock(bad), null, bad);
});

test("durations read short", () => {
  assert.equal(duration(45), "45 min");
  assert.equal(duration(60), "1 h");
  assert.equal(duration(90), "1 h 30");
});

test("next free half hour skips busy time", () => {
  const busy = [{ s: 540, e: 630 }, { s: 660, e: 690 }];
  assert.deepEqual(nextFree(busy, 545), [630, 660]); // 10:30 is free, 11:00 is not
  assert.deepEqual(nextFree([], 545), [570, 630]);
  assert.deepEqual(nextFree(busy, 680), [690, 750]);
  assert.deepEqual(nextFree([], 1430), [1410, 1440]);
});

test("quick add reads times and days", () => {
  const fri = new Date(2026, 11, 18, 10); // Friday
  const q = (t) => {
    const r = quickParse(t, fri);
    return [r.title, r.date && r.date.getDate(), r.s, r.e];
  };
  assert.deepEqual(q("Gym 18:00-19:30"), ["Gym", null, 1080, 1170]);
  assert.deepEqual(q("Dinner tomorrow 8pm"), ["Dinner", 19, 1200, null]);
  assert.deepEqual(q("Call Sam monday at 3:15pm for 30m"), ["Call Sam", 21, 915, 945]);
  assert.deepEqual(q("Run 6-7pm"), ["Run", null, 1080, 1140]);
  assert.deepEqual(q("Brunch 11-1pm"), ["Brunch", null, 660, 780]);
  assert.deepEqual(q("Party 22:00 to 01:00"), ["Party", null, 1320, 1500]);
  assert.deepEqual(q("Review friday"), ["Review", 18, null, null]);
  assert.deepEqual(q("Review next friday"), ["Review", 25, null, null]);
  assert.deepEqual(q("Lecture 9am for 1.5h"), ["Lecture", null, 540, 630]);
  assert.deepEqual(q("Problem sheet 7"), ["Problem sheet 7", null, null, null]);
  assert.deepEqual(q("Pages 7-8"), ["Pages 7-8", null, null, null]);
  // am/pm on one side only goes to the other side.
  assert.deepEqual(q("Dinner 7pm-9"), ["Dinner", null, 1140, 1260]);
  assert.deepEqual(q("Gym 8:30-9pm"), ["Gym", null, 1230, 1260]);
  assert.deepEqual(q("Party 10pm-12"), ["Party", null, 1320, 1440]);
  assert.deepEqual(q("Run 6p-7:30"), ["Run", null, 1080, 1170]);
  // Every match is tried, and a lone a or p must touch the digit.
  assert.deepEqual(q("Read 3 chapters at 8pm"), ["Read 3 chapters", null, 1200, null]);
  assert.deepEqual(q("Take pills 2 a day"), ["Take pills 2 a day", null, null, null]);
  // With a point it is money or a version, but for am/pm or "at".
  assert.deepEqual(q("Python 3.10 course"), ["Python 3.10 course", null, null, null]);
  assert.deepEqual(q("Run at 6.30"), ["Run", null, 390, null]);
  assert.deepEqual(q("Run 6.30-7.30pm"), ["Run", null, 1110, 1170]);
  assert.deepEqual(q("Black Friday sale 9:00"), ["Black Friday sale", null, 540, null]);
  assert.deepEqual(q("Trip 24/12 9:00"), ["Trip", 24, 540, null]);
  assert.deepEqual(q("Walk 6 pm"), ["Walk", null, 1080, null]);
});

test("all-day dates are written local", () => {
  assert.equal(ymd(new Date(2026, 0, 5)), "2026-01-05");
});

test("days between dates hold across clock changes", () => {
  assert.equal(daysBetween(new Date(2026, 2, 28, 23), new Date(2026, 2, 30, 1)), 2); // spring forward in between
  assert.equal(daysBetween(new Date(2026, 9, 26), new Date(2026, 9, 24)), -2);
});

test("month grid runs whole weeks, Monday to Monday", () => {
  const ymdOf = ([a, b]) => [ymd(a), ymd(b)];
  assert.deepEqual(ymdOf(monthRange(new Date(2026, 11, 18))), ["2026-11-30", "2027-01-04"]); // December 2026: 5 weeks
  assert.deepEqual(ymdOf(monthRange(new Date(2026, 5, 10))), ["2026-06-01", "2026-07-06"]); // June starts on a Monday
  assert.deepEqual(ymdOf(monthRange(new Date(2026, 7, 31))), ["2026-07-27", "2026-09-07"]); // August: 6 weeks
  assert.deepEqual(ymdOf(monthRange(new Date(2026, 1, 1))), ["2026-01-26", "2026-03-02"]);
});

test("view steps move a day, a week or a month", () => {
  const d = new Date(2026, 0, 31);
  assert.equal(ymd(step("day", d, 1)), "2026-02-01");
  assert.equal(ymd(step("week", d, -1)), "2026-01-24");
  assert.equal(ymd(step("month", d, 1)), "2026-02-28"); // cut to the month's end
  assert.equal(ymd(step("month", d, -1)), "2025-12-31");
  assert.equal(ymd(step("month", new Date(2026, 2, 31), -1)), "2026-02-28");
  assert.equal(ymd(step("week", new Date(2026, 2, 26), 1)), "2026-04-02"); // across the clock change
});

test("timed events clip to the day they are drawn on", () => {
  const day = new Date(2026, 11, 18);
  const evs = [
    { id: "a", all_day: false, start: "2026-12-18T09:00:00Z", end: "2026-12-18T10:30:00Z" },
    { id: "b", all_day: false, start: "2026-12-17T23:00:00Z", end: "2026-12-18T01:00:00Z" }, // from last night
    { id: "c", all_day: false, start: "2026-12-19T09:00:00Z", end: "2026-12-19T10:00:00Z" }, // tomorrow
    { id: "d", all_day: true, start: "2026-12-18", end: "2026-12-19" },
    { id: "e", all_day: false, start: "2026-12-18T12:00:00Z", end: "2026-12-18T12:00:00Z" }, // no length
  ];
  const on = timedOn(evs, day).map((x) => [x.id, x.s, x.e, x.whole]);
  assert.deepEqual(on, [["a", 540, 630, true], ["b", 0, 60, false], ["e", 720, 735, true]]);
  assert.deepEqual(allDayOn(evs, day).map((x) => x.id), ["d"]);
  assert.deepEqual(allDayOn(evs, new Date(2026, 11, 19)).map((x) => x.id), []);
});

test("a block says its real times, not the midnight it is cut at", () => {
  const night = { all_day: false, start: "2026-12-22T22:00:00Z", end: "2026-12-23T06:00:00Z" };
  const lunch = { all_day: false, start: "2026-12-22T13:00:00Z", end: "2026-12-22T13:05:00Z" };
  const [tue, wed] = [new Date(2026, 11, 22), new Date(2026, 11, 23)];
  assert.deepEqual(timesOn(night, tue), { short: "22:00", full: "22:00 – 06:00", spoken: "Tuesday 22:00 to Wednesday 06:00" });
  assert.deepEqual(timesOn(night, wed), { short: "until 06:00", full: "until 06:00", spoken: "Tuesday 22:00 to Wednesday 06:00" });
  assert.deepEqual(timesOn(lunch, tue), { short: "13:00", full: "13:00 – 13:05", spoken: "Tuesday 13:00 to 13:05" }); // drawn as 15 minutes
});

test("a timed event of a day or more is one bar with a card, not blocks that fill the hours", () => {
  const ev = (id, start, end, more = {}) => ({ id, title: id, all_day: false, start, end, ...more });
  const conf = ev("conf", "2026-12-24T09:00:00Z", "2026-12-26T14:00:00Z"), night = ev("night", "2026-12-24T22:00:00Z", "2026-12-25T06:00:00Z"), day = ev("day", "2026-12-24T00:00:00Z", "2026-12-25T00:00:00Z");
  assert.deepEqual([conf, night, day].map(isLong), [true, false, false]);
  const on = (d) => timedOn([conf, night, day], new Date(2026, 11, d)).map((x) => [x.id, x.s, x.e]);
  assert.deepEqual([on(24), on(25)], [[["night", 1320, 1440], ["day", 0, 1440]], [["night", 0, 360]]]);
  const all = runs([conf, night, day]);
  assert.deepEqual(all.map((r) => [r.name, runWhen(r), r.band, r.long]), [["conf", "09:00 · 24 to 26 Dec", true, true]]);
  assert.deepEqual(longThings(all, new Date(2026, 11, 25)).map((r) => r.name), ["conf"]);
  assert.deepEqual([23, 24, 25, 26, 27].map((d) => allDayOn([conf], new Date(2026, 11, d)).map((x) => timesOn(x, new Date(2026, 11, d)).short).join()), ["", "09:00", "All day", "until 14:00", ""]);
  // Two of the same name are two bars, not one.
  assert.equal(runs([conf, ev("two", "2026-12-25T09:00:00Z", "2026-12-27T09:00:00Z", { title: "conf" })]).length, 2);
});

test("a month puts each event on its days, whole days first, a late night only where it starts", () => {
  const ev = (id, start, end, all_day = false) => ({ id, all_day, start, end });
  const list = [ev("late", "2026-12-22T22:00:00Z", "2026-12-23T06:00:00Z"), ev("noon", "2026-12-22T12:00:00Z", "2026-12-22T13:00:00Z"), ev("trip", "2026-12-20", "2026-12-23", true), ev("conf", "2026-12-23T09:00:00Z", "2026-12-25T09:00:00Z"), ev("out", "2026-12-30", "2026-12-31", true)];
  assert.deepEqual(perDay(list, new Date(2026, 11, 21), 4).map((d) => d.map((e) => e.id).join(" ")), ["trip", "trip noon late", "conf", "conf"]);
});

test("the picked day holds for the date it was picked on, then the calendar is on today again", () => {
  const at = (t) => dayKept(t, new Date(2026, 11, 23, 9)).toDateString();
  assert.equal(at("2026-12-31 2026-12-23"), "Thu Dec 31 2026");
  for (const old of ["2026-12-22 2026-12-22", null, "", "1766361600000", "x 2026-12-23"]) assert.equal(at(old), "Wed Dec 23 2026");
});

test("a typed end keeps the last day of an event over days, and an early one means tomorrow", () => {
  const sat = 2 * 1440 + 14 * 60, fri = 1440 + 14 * 60, nine = 9 * 60;
  assert.equal(endAt(15 * 60, nine, sat), 2 * 1440 + 15 * 60);
  assert.equal(endAt(60, nine, fri), 1440 + 60); // the "1" of "15:00" on the way
  assert.equal(endAt(15 * 60, nine, fri), 1440 + 15 * 60);
  assert.equal(endAt(8 * 60, nine, 10 * 60), 1440 + 8 * 60);
  assert.equal(endAt(11 * 60, nine, 10 * 60), 11 * 60);
  assert.equal(endAt(23 * 60, 22 * 60, 1440 + 6 * 60), 23 * 60); // a night made short again
  assert.deepEqual([daysFor(nine, sat), daysFor(22 * 60, 1440 + 360), daysFor(0, 1440), daysFor(0, 2 * 1440)], [3, 1, 1, 2]);
});

test("bars span their days, stack when they overlap, and know their ends", () => {
  const mon = new Date(2026, 11, 14);
  const evs = [
    { id: "trip", title: "Trip", all_day: true, start: "2026-12-12", end: "2026-12-16" }, // began last week, ends Tue
    { id: "bin", title: "Bin", all_day: true, start: "2026-12-15", end: "2026-12-16" },
    { id: "fest", title: "Fest", all_day: true, start: "2026-12-19", end: "2026-12-23" }, // runs into next week
    { id: "gone", title: "Gone", all_day: true, start: "2026-12-01", end: "2026-12-02" },
    { id: "call", title: "Call", all_day: false, start: "2026-12-15T09:00:00Z", end: "2026-12-15T10:00:00Z" },
  ];
  const bars = barsIn(runs(evs), mon, 7);
  const by = Object.fromEntries(bars.map((b) => [b.run.events[0].id, [b.s, b.e, b.row, b.head, b.tail]]));
  assert.deepEqual(by, { trip: [0, 2, 0, false, true], bin: [1, 2, 1, true, true], fest: [5, 7, 0, true, false] });
});

test("title marks: - is a period, * a birthday", () => {
  assert.deepEqual(mark("-Exam season"), { kind: "period", name: "Exam season" });
  assert.deepEqual(mark(" *Mum "), { kind: "birthday", name: "Mum" });
  assert.deepEqual(mark("Gym"), { kind: "event", name: "Gym" });
  assert.deepEqual(mark("-"), { kind: "event", name: "-" });
  assert.equal(tone("Mum", "birthday"), "var(--gold)");
  assert.equal(tone("Christmas holiday", "event"), tone("christmas holiday", "period"));
  assert.match(tone("Exam season", "period"), /^var\(--ring-[13456]\)$/);
});

test("runs join all-day and overnight days, never a timed event of one day", () => {
  const day = (d, h = 7) => `2026-12-${String(d).padStart(2, "0")}T0${h}:00:00Z`;
  const evs = [
    // A daily shift from 16:00 to 20:00: each day has its own, no bar.
    ...[20, 21, 22, 23, 24].map((d) => ({ id: `run${d}`, title: "Work", all_day: false, start: `2026-12-${d}T16:00:00Z`, end: `2026-12-${d}T20:00:00Z`, recurring_id: "run" })),
    // A night shift runs past midnight, so its touching days are one bar.
    ...[14, 15, 16].map((d) => ({ id: `n${d}`, title: "Night shift", all_day: false, start: `2026-12-${d}T22:00:00Z`, end: `2026-12-${d + 1}T06:00:00Z`, recurring_id: "night" })),
    // A weekly repeat does not touch, so it is no band.
    { id: "w1", title: "Club", all_day: false, start: day(1), end: day(1, 8), recurring_id: "club" },
    { id: "w2", title: "Club", all_day: false, start: day(8), end: day(8, 8), recurring_id: "club" },
    // Christmas holiday made as one all-day event per day, without a repeat id.
    ...[21, 22, 23].map((d) => ({ id: `x${d}`, title: "Christmas holiday", all_day: true, start: `2026-12-${d}`, end: `2026-12-${d + 1}` })),
    { id: "exam", title: "-Exam season", all_day: true, start: "2027-01-12", end: "2027-01-22" },
    { id: "mum", title: "*Mum", all_day: true, start: "2027-01-08", end: "2027-01-09" },
    { id: "gym", title: "Gym", all_day: false, start: day(20, 6), end: day(20, 7) },
  ];
  const got = runs(evs).map((r) => [r.name, r.kind, r.events.length, r.band, r.from.getDate(), r.to.getDate()]);
  assert.deepEqual(got, [
    ["Night shift", "event", 3, true, 14, 18],
    ["Christmas holiday", "event", 3, true, 21, 24],
    ["Mum", "birthday", 1, false, 8, 9],
    ["Exam season", "period", 1, true, 12, 22],
  ]);
  const [night, xmas, mum, exam] = runs(evs);
  assert.equal(runWhen(xmas), "21 to 23 Dec");
  assert.equal(runWhen(night), "22:00 · 14 to 17 Dec");
  assert.equal(runWhen(mum), "");
  assert.equal(runWhen(exam), "12 to 21 Jan");
  assert.equal(xmas.tone, tone("Christmas holiday", "event"));
});

test("span labels cross months and a timed event past midnight touches two days", () => {
  assert.equal(spanLabel(new Date(2026, 11, 21), new Date(2027, 0, 4)), "21 Dec to 3 Jan");
  assert.equal(spanLabel(new Date(2026, 11, 21), new Date(2026, 11, 22)), "21 Dec");
  const [a, b] = daysOf({ all_day: false, start: "2026-12-18T23:00:00Z", end: "2026-12-19T01:00:00Z" });
  assert.deepEqual([a.getDate(), b.getDate()], [18, 20]);
  const [c, d] = daysOf({ all_day: false, start: "2026-12-18T09:00:00Z", end: "2026-12-19T00:00:00Z" }); // ends at midnight
  assert.deepEqual([c.getDate(), d.getDate()], [18, 19]);
});

test("a run's click opens the day's own instance", async () => {
  const { instanceOn } = await import("../src/lib/calendar-time.ts");
  const [r] = runs([20, 21, 22].map((d) => ({ id: `x${d}`, title: "Hol", all_day: true, start: `2026-12-${d}`, end: `2026-12-${d + 1}` })));
  assert.equal(instanceOn(r, new Date(2026, 11, 21)).id, "x21");
  assert.equal(instanceOn(r, new Date(2026, 11, 30)).id, "x20");
});

test("a bar's quiet part is its time and days", () => {
  const xmas = runs([{ id: "a", title: "Christmas holiday", start: "2026-12-21", end: "2026-12-24", all_day: true }])[0];
  assert.equal(runWhen(xmas), "21 to 23 Dec");
  const bin = runs([{ id: "b", title: "Bin day", start: "2026-12-21", end: "2026-12-22", all_day: true }])[0];
  assert.equal(runWhen(bin), "");
});

test("a drag is the time its pixels are, the same at night as by day", () => {
  assert.equal(dragged(60, 1), 60);
  assert.equal(dragged(-75, 0.5), -150);
  assert.equal(dragged(7, 1), 0); // under half a step
});

test("each hour is as tall as the next: the labels thin out in a low window, evenly", () => {
  assert.deepEqual([1, 0.25, 0.2, 0.12, 0.05].map(labelled), [1, 1, 2, 3, 6]);
});

test("short blocks keep their own lane", () => {
  // Two one-hour events back to back in a low window: each is drawn taller than its hour, so they sit side by side.
  const [a, b] = drawnLanes([{ s: 180, e: 240, end: "04:00" }, { s: 240, e: 300, end: "05:00" }], 0.2);
  assert.deepEqual([a.cols, a.e, b.col, b.e, a.end], [2, 240, 1, 300, "04:00"]);
});

test("a finger just beside a short block means that block, never a neighbour's lane or a tall one", () => {
  const laid = drawnLanes([{ id: "a", s: 600, e: 615 }, { id: "b", s: 610, e: 700 }, { id: "c", s: 900, e: 915 }], 0.6, MIN_EV_TOUCH);
  const at = (x, min, dy) => beside(laid, x, min * 0.6 + dy, 0.6, MIN_EV_TOUCH)?.id;
  assert.deepEqual(laid.map((e) => e.cols), [2, 2, 1]);
  assert.equal(at(0.2, 600, 32), "a");
  assert.equal(at(0.2, 600, -6), "a");
  assert.equal(at(0.7, 600, -6), undefined); // the lane of b, which is tall
  assert.equal(at(0.9, 900, 34), "c");
  assert.equal(at(0.9, 900, 40), undefined);
});

test("only changed fields are kept, dates by their time", () => {
  const was = { title: "Gym", date: new Date(2026, 11, 22), s: 60 };
  assert.deepEqual(changes(was, { ...was, date: new Date(2026, 11, 22) }), {});
  assert.deepEqual(changes(was, { ...was, title: "Gym with Sam", s: 90 }), { title: "Gym with Sam", s: 90 });
});

test("months step across years", () => {
  assert.equal(ymd(addMonths(new Date(2026, 11, 19), 12)), "2027-12-01");
  assert.equal(ymd(addMonths(new Date(2026, 11, 19), 1)), "2027-01-01");
  assert.equal(ymd(addMonths(new Date(2026, 0, 31), -1)), "2025-12-01");
});

test("Year periods: a - title, or 5 days or more; a repeating shift never", () => {
  const ev = (id, title, start, end, extra = {}) => ({ id, title, start, end, all_day: false, ...extra });
  const run = (evs) => runs(evs)[0];
  const shift = [ev("a", "Work 4-8pm", "2026-12-07T16:00:00Z", "2026-12-07T20:00:00Z", { recurring_id: "w" }), ev("b", "Work 4-8pm", "2026-12-08T16:00:00Z", "2026-12-08T20:00:00Z", { recurring_id: "w" })];
  assert.equal(runs(shift).length, 0); // no bar: each day has its own
  const week = Array.from({ length: 5 }, (_, i) => ev("c" + i, "Night", `2026-12-0${7 + i}T22:00:00Z`, `2026-12-0${8 + i}T06:00:00Z`, { recurring_id: "n" }));
  assert.equal(run(week).band, true); // overnight days join
});

test("Year month grid: Dec 2026 starts on a Tuesday, blanks before it", async () => {
  const { monthCells } = await import("../src/lib/plan-logic.ts");
  const w = monthCells(2026, 11)[0];
  assert.deepEqual(w.map((d) => d === null), [true, false, false, false, false, false, false]);
  assert.match(w[1], /2026-12-01/);
});

test("day counts for the cards beside the day", () => {
  const d = (m, n, y = 2026) => new Date(y, m - 1, n);
  const count = (from, to, day, today = day) => dayCount(from, to, day, today);
  // one day
  assert.equal(count(d(12, 22), d(12, 23), d(12, 22)).text, "Today");
  assert.equal(count(d(12, 22), d(12, 23), d(12, 22), d(12, 1)).text, "All day");
  assert.equal(count(d(12, 23), d(12, 24), d(12, 22)).text, "Tomorrow");
  // first and last day of 14
  assert.deepEqual(count(d(12, 20), d(1, 3, 2027), d(12, 20)), { text: "Day 1 of 14", part: 1 / 14 });
  assert.deepEqual(count(d(12, 20), d(1, 3, 2027), d(1, 2, 2027)), { text: "Day 14 of 14", part: 1 });
  assert.equal(count(d(12, 20), d(1, 3, 2027), d(1, 3, 2027)).text, "Ended 2 Jan");
  // across a clock change (29 March 2026 in the UK and the EU) and New Year
  assert.equal(count(d(3, 28), d(3, 31), d(3, 30)).text, "Day 3 of 3");
  assert.equal(count(d(1, 2, 2027), d(1, 5, 2027), d(12, 30)).text, "In 3 days");
  assert.equal(count(d(12, 23), d(12, 26), d(12, 22)).text, "Starts tomorrow");
  assert.equal(count(d(1, 2, 2027), d(1, 5, 2027), d(12, 30), d(12, 22)).text, "Starts 2 Jan");
  assert.equal(count(d(1, 3, 2027), d(1, 4, 2027), d(12, 31), d(12, 27)).text, "3 Jan", "a birthday does not start");
});

test("cards: one-day events, then running ones, then the next 7 days", () => {
  const r = (name, from, to, timed = false, kind = "event") => ({ name, from: new Date(2026, 11, from), to: new Date(2026, 11, to), timed, kind });
  const all = [r("soon", 25, 26), r("running", 20, 30), r("bin", 22, 23), r("run", 22, 27, true), r("over", 20, 22), r("far", 30, 31), r("exams", 21, 24, true, "period")];
  assert.deepEqual(longThings(all, new Date(2026, 11, 22)).map((x) => x.name), ["bin", "running", "exams", "soon"]);
  assert.deepEqual(longThings(all, new Date(2026, 11, 22), 0).map((x) => x.name), ["bin", "running", "exams"]);
});

test("an event that stands in two calendars is drawn once", () => {
  const evs = [{ id: "a", calendar_id: "demo" }, { id: "b", calendar_id: "demo" }, { id: "a", calendar_id: "uni" }];
  assert.deepEqual(once(evs).map((e) => e.calendar_id + e.id), ["demoa", "demob"]);
});

test("a card saves its own change on the event as it is now", () => {
  const opened = { title: "Dentist", note: "", start: "2026-12-23T10:00:00.000Z", end: "2026-12-23T11:00:00.000Z", all_day: false };
  const now = { ...opened, note: "Bring the card", start: "2026-12-23T12:00:00+00:00", end: "2026-12-23T13:00:00+00:00" }; // it came in while the card was open
  assert.deepEqual(onto(opened, { ...opened, title: "Dentist, Maya" }, now), { ...now, title: "Dentist, Maya" });
  assert.deepEqual(onto(opened, { ...opened }, now), now);
  assert.equal(onto({ ...opened, note: now.note }, { ...opened, note: "" }, now).note, "", "a note taken out is taken out");
  assert.equal(onto(opened, { ...opened, note: "Ask for a bill" }, now).note, "Bring the card\nAsk for a bill", "two new notes both stay");
  const late = onto(opened, { ...opened, end: "2026-12-23T11:30:00.000Z" }, now);
  assert.deepEqual([late.start, late.end, late.note], [opened.start, "2026-12-23T11:30:00.000Z", "Bring the card"], "start and end go together");
});
