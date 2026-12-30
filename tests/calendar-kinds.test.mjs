// The kinds of the view Details and the one line of each event there (src/lib/calendar/kinds.ts). Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { calsOf, dueWords, kindName, tagFor, inOrder, linesOf, lineWords, months, sorter } from "../src/lib/calendar/kinds.ts";
import { atMinutes, ymd } from "../src/lib/calendar-time.ts";

const D = (s) => { const [y, m, d] = s.split("-").map(Number); return new Date(y, m - 1, d); };
const main = { id: "me", name: "Alex", primary: true }, uni = { id: "u", name: "Uni" }, gym = { id: "g", name: "Gym" };
const ev = (title, calendar_id = "me", more = {}) => ({ id: title, calendar_id, title, start: "", end: "", all_day: false, ...more });

test("a calendar called Uni is Lessons as a whole, and in the main calendar the names of the events say it", () => {
  const with_ = sorter([main, uni, gym]), without = sorter([main, gym]);
  assert.deepEqual([ev("Problem sheet", "u"), ev("Lecture"), ev("Shift"), ev("Push day", "g")].map(with_), ["lessons", "lessons", "work", null], "an older lecture in the main calendar stays with the lessons when a calendar for them comes");
  assert.deepEqual([ev("Shift", "g"), ev("Lecture", "g"), ev("Dentist", "w")].map(sorter([main, gym, { id: "w", name: "Work" }])), [null, null, "work"], "where it was put counts, not its title");
  assert.deepEqual([ev("Maths lecture"), ev("Lab"), ev("Lab report due"), ev("Dentist")].map(without), ["lessons", "lessons", null, null]);
  assert.deepEqual(calsOf("lessons", [main, uni, gym]).map((c) => c.id), ["u"]);
  assert.deepEqual(calsOf("work", [{ id: "w", name: "School job" }]).length + calsOf("lessons", [{ id: "w", name: "School job" }]).length, 1, "one calendar is one kind");
  assert.deepEqual(calsOf("travel", [{ id: "t", name: "travel" }]), []);
});

test("work is the job, not every name with the word in it", () => {
  const kind = sorter([main]);
  assert.deepEqual(["Work", "work 4-8pm", "Late shift", "At work", "Deep work: Life OS", "Work on the essay", "Work out", "Homework", "Workshop"].map((t) => kind(ev(t))),
    ["work", "work", "work", "work", null, null, null, null, "lessons"]);
  assert.deepEqual([kind(ev("-Term one")), kind(ev("*Mum")), kind(ev("-Shift week"))], ["periods", "birthdays", "periods"]);
});

test("a line says its day, what else there is, and how far off it is", () => {
  const now = new Date(2026, 11, 24, 17, 30), at = (d, h, m = 0) => atMinutes(D(d), h * 60 + m), words = (...a) => Object.values(lineWords(...a, now)).join(" | ");
  assert.deepEqual([
    words(at("2026-12-24", 16), at("2026-12-24", 20), false), words(at("2026-12-24", 23), at("2026-12-25", 1), false),
    words(at("2026-12-25", 16), at("2026-12-25", 20), false), words(at("2027-01-01", 9), at("2027-01-01", 10), false),
    words(at("2026-12-24", 16), at("2026-12-26", 9), false),
  ], ["Now | until 20:00 | ", "Thu 24 | 23:00 | Today", "Fri 25 | 16:00 | Tomorrow", "Fri 1 | 09:00 | In 8 days", "Now | until Sat 26 Dec 09:00 | "]);
  assert.deepEqual([
    words(D("2026-12-24"), D("2026-12-25"), true), words(D("2026-12-20"), D("2026-12-25"), true), words(D("2026-12-20"), D("2026-12-27"), true),
    words(D("2026-12-25"), D("2026-12-26"), true), words(D("2026-12-26"), D("2026-12-29"), true), words(D("2026-12-01"), D("2027-12-02"), true),
  ], ["Now | all day | ", "Now | until today | ", "Now | until Sat 26 Dec | 3 days left", "Fri 25 |  | Tomorrow", "Sat 26 | to Mon 28 Dec · 3 days | In 2 days", "Now | until Wed 1 Dec 2027 | 343 days left"]);
  assert.deepEqual([dueWords("2026-12-21", null, now), dueWords("2026-12-23", null, now), dueWords("2026-12-24", 900, now)].map((w) => Object.values(w).join(" | ")),
    ["Mon 21 |  | 3 days late", "Wed 23 |  | 1 day late", "Thu 24 | 15:00 | Today"]);
});

test("one list: what is on now first and without a head, then a head for each month, with its year when it is another one", () => {
  const now = new Date(2026, 11, 24, 17, 30), row = (name, d, on = false) => ({ name, from: D(d), now: on });
  const got = months(inOrder([row("Trip", "2027-01-12"), row("Late to-do", "2026-11-30"), row("Term", "2026-09-20", true), row("B", "2026-12-28"), row("A", "2026-12-28"), row("Far", "2027-12-01")]), now);
  assert.deepEqual(got.map((g) => [g.name, ...g.rows.map((r) => r.name)]), [["", "Term"], ["November", "Late to-do"], ["December", "A", "B"], ["January 2027", "Trip"], ["December 2027", "Far"]]);
});

test("a repeat has one line with its next day, and what is on now stands first", () => {
  const now = new Date(2026, 11, 24, 17, 30), timed = (id, title, d, h, rec) => ({ id, calendar_id: "me", title, all_day: false, recurring_id: rec, start: atMinutes(D(d), h * 60).toISOString(), end: atMinutes(D(d), h * 60 + 60).toISOString() });
  const got = linesOf([
    timed("a3", "Shift", "2027-01-01", 16, "a"), timed("a1", "Shift", "2026-12-18", 16, "a"), timed("a2", "Shift", "2026-12-25", 16, "a"),
    timed("b", "Dinner", "2026-12-24", 20), timed("c", "Call", "2026-12-24", 17), timed("d", "Breakfast", "2026-12-24", 8),
    { id: "e", calendar_id: "me", title: "*Mum", all_day: true, start: "2026-12-28", end: "2026-12-29" },
    { id: "f1", calendar_id: "me", title: "Rent", all_day: true, start: "2027-01-01", end: "2027-01-02" }, { id: "f2", calendar_id: "me", title: "rent", all_day: true, start: "2027-02-01", end: "2027-02-02" },
    ...["2026-12-28", "2027-01-28", "2027-02-28", "2027-03-28", "2027-04-28", "2027-05-28", "2027-06-28", "2027-07-28", "2027-08-28", "2027-09-28"].map((d, i) => timed(`m${i}`, "Club", d, 9, "m")),
  ], now);
  assert.deepEqual(got.map((l) => [l.name, l.ev.id, l.now, l.date, l.more]), [
    ["Call", "c", true, "Now", "until 18:00"], ["Dinner", "b", false, "Thu 24", "20:00"], ["Shift", "a2", false, "Fri 25", "16:00 · repeats Fri"],
    ["Mum", "e", false, "Mon 28", ""], ["Club", "m0", false, "Mon 28", "09:00"], ["Rent", "f1", false, "Fri 1", ""], ["rent", "f2", false, "Mon 1", ""],
  ]);
  assert.equal(ymd(got[2].from), "2026-12-25");
});

test("a birthday is one line, the next one, also where the list reaches into a third year", () => {
  const b = (y) => ({ id: `bd:Leo:${y}`, calendar_id: "people", title: "*Leo", all_day: true, start: `${y}-01-03`, end: `${y}-01-04` });
  assert.deepEqual(linesOf([b(2026), b(2027), b(2028)], new Date(2026, 11, 27)).map((l) => [l.name, l.ev.id, l.left]), [["Leo", "bd:Leo:2027", "In 7 days"]]);
});

test("the card that brings Google Calendar in stands in Details and on Start here, and nowhere else", () => {
  const src = new URL("../src/", import.meta.url), files = fs.readdirSync(src, { recursive: true }).filter((f) => /\.(svelte|ts)$/.test(f)).map((f) => f.replaceAll("\\", "/"));
  const has = (re) => files.filter((f) => re.test(fs.readFileSync(new URL(f.replace(/[[\]]/g, encodeURIComponent), src), "utf8"))).sort();
  assert.deepEqual(has(/<Gate /), ["lib/calendar/Details.svelte", "routes/settings/start/+page.svelte"]);
  assert.deepEqual(has(/Bring your Google/), ["lib/calendar/Gate.svelte"]);
  assert.match(fs.readFileSync(new URL("lib/calendar/CalendarPage.svelte", src), "utf8"), /\{#if gate[^\n]*<p class="nocal[^\n]*href="\/calendar\/details">Set it up<\/a>\{\/if\}<\/p>\{\/if\}/, "the calendar says one line, and only with no calendar at all");
});

test("a kind has the name of its one calendar, and a new event the tag that its name says", () => {
  const work = { id: "w", name: "Work" }, all = [main, uni, gym, work];
  assert.deepEqual([kindName("lessons", all, "Lessons"), kindName("lessons", [main, gym], "Lessons"), kindName("lessons", [uni, { id: "s", name: "School" }], "Lessons")], ["Uni", "Lessons", "Lessons"]);
  assert.deepEqual(["Maths lecture", "Late shift", "push DAY", "Uni open day", "Dentist", "Unicorn film", ""].map((t) => tagFor(t, all, [ev("Push day", "g")])), ["u", "w", "g", "u", "", "", ""]);
});

test("everything in a calendar called Birthdays is a birthday, so it stands in a list", () => {
  assert.equal(sorter([main, { id: "b", name: "Birthdays" }])(ev("Sam", "b")), "birthdays");
});
