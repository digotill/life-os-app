// The calendar page's own logic: quiet periods, the gym plan, a to-do with a time, the words of a repeat, and the four views.
import test from "node:test";
import assert from "node:assert/strict";
import { plain } from "../src/lib/calendar/note.ts";
import { dayAhead, thereAt, thereWords } from "../src/lib/calendar/there.ts";
import { copyWords, countWords, sharedWords, trouble } from "../src/lib/calendar/copy-words.ts";
import { freeColor } from "../src/lib/calendar/colors.ts";
import { easter, holidays, quietIn, quietOn, dayOf, periodName, periodTitle } from "../src/lib/calendar/quiet.ts";
import { gymOn, parseWhen } from "../src/lib/calendar/gymdays.ts";
import { todoTime, withTime } from "../src/lib/calendar/todo-time.ts";
import { lastDay, ruleWords } from "../src/lib/calendar/repeat.ts";
import { loads, stepOf, viewOf, wheelSteps, wider, yearFrom } from "../src/lib/calendar/view.ts";
import { ymd } from "../src/lib/calendar-time.ts";

const D = (s) => { const [y, m, d] = s.split("-").map(Number); return new Date(y, m - 1, d); };
const all = (id, title, start, end) => ({ id, title, start, end, all_day: true });
const say = (q) => `${q.name} ${ymd(q.from)} ${ymd(q.to)}`;

test("Easter falls on its Sunday, and the holidays round it follow", () => {
  assert.deepEqual([2024, 2025, 2026, 2027, 2038].map((y) => ymd(easter(y))), ["2024-03-31", "2025-04-20", "2026-04-05", "2027-03-28", "2038-04-25"]);
  assert.deepEqual(holidays(D("2026-12-01"), D("2027-12-01")).map(say), [
    "Christmas 2026-12-24 2026-12-27", "New Year 2026-12-31 2027-01-02", "Carnival 2027-02-06 2027-02-10", "Easter 2027-03-26 2027-03-30",
  ]);
  assert.deepEqual(holidays(D("2027-01-01"), D("2027-01-05")).map(say), ["New Year 2026-12-31 2027-01-02"], "a holiday that began last year still shows");
});

test("a holiday, a trip and a stretch of days each stand once", () => {
  const events = [
    all("a", "Christmas Day", "2026-12-25", "2026-12-26"),
    all("b", "Boxing Day", "2026-12-26", "2026-12-27"),
    all("c", "Christmas dinner", "2026-12-25", "2026-12-26"),
    all("d", "Trip to Porto", "2026-12-27", "2026-12-30"),
    all("e", "-Exam season", "2027-01-11", "2027-01-30"),
    all("f", "Bin day", "2026-12-23", "2026-12-24"),
    all("g", "*Mum", "2027-01-03", "2027-01-04"),
  ];
  const trips = [{ file: "porto.md", name: "Porto", from: "2026-12-27", to: "2027-01-03" }, { file: "someday.md", name: "Japan", from: "", to: "" }];
  const { quiet, taken } = quietIn(events, trips, D("2026-12-01"), D("2027-02-01"));
  assert.deepEqual(quiet.map(say), ["Christmas 2026-12-24 2026-12-27", "Porto 2026-12-27 2027-01-04", "New Year 2026-12-31 2027-01-02", "Exam season 2027-01-11 2027-01-30"]);
  assert.deepEqual([...taken].sort(), ["a", "b", "d", "e"], "a dinner, a bin day and a birthday stay things of their day");
  assert.equal(quiet[0].events[0].id, "a", "the name opens the event of Google");
  assert.deepEqual(quietOn(quiet, D("2027-01-01")).map((q) => q.name), ["New Year", "Porto"], "the shortest first");
  assert.equal(dayOf(quiet[1], D("2026-12-28")), "Day 2 of 8");
});

test("Demo's own Christmas takes the place of the computed one", () => {
  const { quiet, taken } = quietIn([all("a", "Christmas holiday", "2026-12-20", "2027-01-04"), all("b", "Christmas Day", "2026-12-25", "2026-12-26")], [], D("2026-12-01"), D("2027-01-01"));
  assert.deepEqual(quiet.map((q) => q.name), ["Christmas holiday", "New Year"]);
  assert.deepEqual([...taken].sort(), ["a", "b"]);
});

test("a night shift and a one-day event are no quiet periods", () => {
  const night = { id: "n", title: "Night shift", start: "2026-12-21T22:00:00", end: "2026-12-22T06:00:00", all_day: false, recurring_id: "r" };
  const { quiet } = quietIn([night, { ...night, id: "m", start: "2026-12-22T22:00:00", end: "2026-12-23T06:00:00" }, all("f", "Bin day", "2026-12-23", "2026-12-24")], [], D("2026-12-20"), D("2026-12-24"));
  assert.deepEqual(quiet, []);
});

test("a gym plan is read as a person writes it", () => {
  assert.deepEqual(parseWhen("Mon, Thu 18:00"), { days: [0, 3], at: 1080 });
  assert.deepEqual(parseWhen("tuesday and friday 6pm"), { days: [1, 4], at: 1080 });
  assert.deepEqual(parseWhen("18:30"), { days: [], at: 1110 });
  assert.deepEqual(parseWhen("Saturday"), { days: [5], at: null });
  assert.equal(parseWhen("every day 7:00").days.length, 7);
  for (const none of ["", "when I can", "3 times"]) assert.equal(parseWhen(none), null, none);
});

test("the gym plan shows from today on, once, and not beside Demo's own event", () => {
  const routines = [{ name: "Push", when: "Mon, Thu 18:00" }, { name: "Pull", when: "19:00" }, { name: "Legs", when: "Sat" }, { name: "Arms" }];
  const week = Array.from({ length: 7 }, (_, i) => new Date(2026, 11, 21 + i));
  const next = { routine: { name: "Pull" }, date: "2026-12-25" };
  const on = (titles) => gymOn(routines, [{ date: "2026-12-24", routine: "push" }], next, week, "2026-12-23", titles).map((g) => `${g.day} ${g.name} ${g.at} ${g.done}`);
  assert.deepEqual(on(), ["2026-12-24 Push 1080 true", "2026-12-25 Pull 1140 false", "2026-12-26 Legs null false"], "Monday is over");
  assert.deepEqual(on((d) => (d.getDate() === 24 ? ["Push day"] : ["Pushover film"])), ["2026-12-25 Pull 1140 false", "2026-12-26 Legs null false"]);
});

test("a to-do keeps its time and its length in its own line", () => {
  assert.deepEqual(todoTime("Write the essay 15:00-15:45"), { name: "Write the essay", s: 900, e: 945 });
  assert.deepEqual(todoTime("Call mum 9:05"), { name: "Call mum", s: 545, e: 575 }, "only a start: half an hour");
  assert.deepEqual(todoTime("Late one 23:45"), { name: "Late one", s: 1425, e: 1440 });
  assert.deepEqual(todoTime("Odd 15:00-14:00"), { name: "Odd", s: 900, e: 930 });
  for (const none of ["Call mum", "15:00", "Score 25:10", "Bus 15:00 to Leeds", "Mix 15:00-15:75"]) assert.equal(todoTime(none), null, none);
  assert.equal(withTime("Write the essay", 900, 945), "Write the essay 15:00-15:45");
  assert.equal(withTime("Write the essay 09:00", 1380, 1500), "Write the essay 23:00-24:00");
  assert.equal(withTime("Write the essay 15:00-15:45", null), "Write the essay");
  assert.deepEqual(todoTime(withTime("X 1:00", 1380, 1500)), { name: "X", s: 1380, e: 1440 }, "what is written is read back");
});

test("a rule of Google is said in words, with its last day", () => {
  assert.equal(ruleWords("RRULE:FREQ=WEEKLY;UNTIL=20270330"), "Every week until 30 Mar 2027");
  assert.equal(ruleWords("RRULE:FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,TH"), "Every 2 weeks on Mon, Thu");
  assert.equal(ruleWords("RRULE:FREQ=MONTHLY;BYDAY=2TU"), "Every month, with its own rule");
  assert.equal(ruleWords("RRULE:FREQ=DAILY;COUNT=5"), "Every day, 5 times");
  assert.equal(ruleWords("RRULE:FREQ=SECONDLY"), "Repeats");
  assert.equal(lastDay("RRULE:FREQ=DAILY"), "");
  const end = new Date(2027, 2, 30, 23, 59, 59).toISOString().replace(/[-:]|\.\d+/g, "");
  assert.equal(lastDay(`RRULE:FREQ=DAILY;UNTIL=${end}`), "2027-03-30", "a time in UTC is the day it is here");
});

test("the page opens on the week, and the views follow each other", () => {
  assert.deepEqual([undefined, "week", "year", "today"].map(viewOf), ["week", "week", "year", "week"]);
  assert.deepEqual([wider("day", 1), wider("month", 1), wider("year", 1), wider("day", -1)], ["week", "year", null, null]);
  assert.deepEqual([viewOf("details"), wider("details", 1), wider("details", -1)], ["details", null, "year"], "Details is no wider time: a scroll does not lead there");
});

test("the year holds the picked day, rolling or from January", () => {
  const now = new Date(2026, 11, 23);
  const from = (day, whole = false) => ymd(yearFrom(D(day), now, whole));
  assert.deepEqual([from("2026-12-23"), from("2027-11-30"), from("2027-12-01"), from("2026-11-30")], ["2026-12-01", "2026-12-01", "2027-12-01", "2025-12-01"]);
  assert.equal(from("2026-12-23", true), "2026-01-01");
  assert.deepEqual(loads("year", now, now, false).map(ymd), ["2026-12-01", "2027-12-01"]);
  assert.equal(ymd(stepOf("year", D("2028-02-29"), 1)), "2029-02-28");
  assert.deepEqual(loads("details", D("2027-05-05"), now, false).map(ymd), ["2026-12-01", "2027-12-01"], "Details looks ahead from today");
});

test("one turn of the wheel is one view, small parts add up", () => {
  const turn = wheelSteps();
  assert.equal(turn(100, 0), 1);
  assert.equal(turn(100, 50), 0, "the same turn goes on");
  assert.equal(turn(100, 330), 1);
  assert.equal(turn(-100, 700), -1);
  assert.deepEqual([turn(1, 2000), turn(1, 2016), turn(1, 2032), turn(1, 2048)], [0, 0, 0, 1], "two fingers on a touchpad come in small parts");
  const page = wheelSteps(50, 420);
  assert.deepEqual([page(20, 0), page(20, 16), page(20, 32), page(100, 300), page(100, 460)], [0, 0, 1, 0, 1], "a plain scroll needs more, and turns one page at a time");
});

test("a note with marks of a web page is shown as words, with the address of its links", () => {
  assert.equal(plain("Bring the blue folder\n2 < 3 & 4 > 1"), null);
  assert.equal(plain("Hi<br>see <a href=\"https://example.com\">this</a>&nbsp;page<ul><li>one</li><li>two</li></ul>"), "Hi\nsee this (https://example.com) page\n- one\n- two");
  assert.equal(plain("Fish &amp; chips &#8364;5 &nothing;"), "Fish & chips \u20ac5 &nothing;");
  assert.equal(plain("<script>alert(1)</script>"), "alert(1)");
});

test("a link that says its own address says it once, and one that is no address stays a word", () => {
  assert.equal(plain('<a href="https://a.example/x">https://a.example/x</a> and <a href="mailto:a@example.com">Sam</a>'), "https://a.example/x and Sam (a@example.com)");
  assert.equal(plain('<a href="javascript:alert(1)">press</a>'), "press");
});

test("an event from another zone also says its time there, and the day when it is another one", () => {
  const at = (h, m = 0) => new Date(2026, 11, 8, h, m);
  assert.equal(thereWords("", at(9), at(10)), "");
  assert.equal(thereWords(Intl.DateTimeFormat().resolvedOptions().timeZone, at(9), at(10)), "");
  assert.equal(thereWords("Nowhere/Land", at(9), at(10)), "");
  const t = (iso) => new Date(iso), says = thereWords("America/Sao_Paulo", t("2026-12-08T12:00:00Z"), t("2026-12-08T13:30:00Z"));
  if (new Date(2026, 11, 8).getTimezoneOffset() !== 180) assert.match(says, /^In Sao Paulo: .*09:00 to 10:30$/);
  assert.match(thereWords("Pacific/Kiritimati", t("2026-12-08T12:00:00Z"), t("2026-12-08T13:00:00Z")), /^In Kiritimati: Wed 02:00 to 03:00$/);
  assert.match(thereWords("+05:30", t("2026-12-08T04:30:00Z"), t("2026-12-08T05:30:00Z")), /^(At \+05:30 from UTC: 10:00 to 11:00|)$/);
});

test("a late evening made far away counts its days by its own clock", () => {
  // 02:00 in Kiritimati is the day before in every other zone but its neighbours, and 23:30 in Pago Pago the day after.
  const here = ymd(new Date("2027-01-05T12:00:00Z"));
  assert.equal(dayAhead("Pacific/Kiritimati", "2027-01-05T12:00:00Z"), here === "2027-01-06" ? 0 : 1);
  assert.equal(dayAhead("Pacific/Pago_Pago", "2027-01-05T10:30:00Z"), ymd(new Date("2027-01-05T10:30:00Z")) === "2027-01-04" ? 0 : -1);
  assert.deepEqual([dayAhead("", "2027-01-05T12:00:00Z"), dayAhead(undefined, "2027-01-05"), dayAhead("Nowhere/Land", "2027-01-05T12:00:00Z")], [0, 0, 0]);
});

test("the card says what the button does, whose calendars stop, and each fault by its name", () => {
  const row = (name, here, days_here, off = []) => ({ name, google: here, here, days_google: days_here, days_here, off });
  const none = { empty: false, at: 0, done: false, say: "", rows: [], notes: [], busy: "", problem: "" };
  assert.match(copyWords("", none, false), /only read\. After that Life OS keeps the calendar itself/);
  assert.match(copyWords("not signed in", none, false), /^Sign in with Google first/);
  assert.match(copyWords("not signed in", none, true), /on the laptop/);
  assert.match(copyWords("not set up", none, false), /where you signed in/);
  assert.match(copyWords("not set up", { ...none, empty: true }, false), /wait until OneDrive is done/);
  assert.match(copyWords("", { ...none, busy: "copy" }, false), /^Reading every event/);

  const cal = (name, writable, shared) => ({ name, writable, shared });
  assert.deepEqual(sharedWords([cal("Demo", true, false), cal("Old", false)]), []);
  assert.deepEqual(sharedWords([cal("Club", false, true)]), ["Club: this one will no longer get changes from its owner. You can only read it."]);
  const two = sharedWords([cal("Club", false, true), cal("Choir", false, true), cal("Family", true, true)]);
  assert.match(two[0], /^Club and Choir: these will no longer get changes from their owners\./);
  assert.match(two[1], /^Family: this one .* they will not see yours\.$/);

  assert.deepEqual(trouble(none), []);
  const off = { ...none, say: "Not everything would be the same here.", rows: [row("Demo", 212, 730, ["“Dentist” on 3 March 2027 is not the same here: the end."]), row("Uni", 58, 114)] };
  assert.deepEqual(trouble(off), ["Nothing was copied. Not everything would be the same here.", "Demo: “Dentist” on 3 March 2027 is not the same here: the end."]);
  assert.deepEqual([trouble({ ...off, busy: "copy" }), trouble({ ...off, done: true })], [[], []]);
  assert.deepEqual(trouble({ ...none, say: "Old words", problem: "offline" }), ["Nothing was copied. You are offline. Connect and press again."]);
  assert.deepEqual(trouble({ ...none, problem: "Google took too long to answer" }), ["Nothing was copied. Google took too long to answer."]);
  assert.deepEqual([countWords(row("Demo", 212, 730)), countWords(row("Gym", 1, 1))], ["212 events, on 730 days", "1 event, on 1 day"]);
});

test("a new calendar gets a colour far from the others", () => {
  const all = [];
  for (let i = 0; i < 4; i++) all.push(freeColor(all));
  assert.equal(new Set(all).size, 4);
  assert.ok(!all.includes("#6b7280") && !all.includes("#8c6648"));
});

test("a period is saved with its dash, and an old one without keeps none while it lasts longer than a day", () => {
  assert.equal(periodName(" - *First semester "), "First semester");
  assert.equal(periodTitle("First semester", 90), "-First semester");
  assert.equal(periodTitle("Easter holiday", 8, "Easter week"), "Easter holiday");
  assert.equal(periodTitle("Easter holiday", 1, "Easter week"), "-Easter holiday"); // one day with no dash would be an event
  assert.equal(periodTitle("Exams", 5, "-Exam season"), "-Exams");
});

test("his own Easter holiday takes the place of the one the app works out", () => {
  const mine = { id: "e", title: "-Easter holiday", start: "2027-03-20", end: "2027-04-05", all_day: true };
  const names = quietIn([mine], [], new Date(2027, 0, 1), new Date(2028, 0, 1)).quiet.map((q) => q.name);
  assert.ok(names.includes("Easter holiday") && !names.includes("Easter"));
});

test("a list says the time of an event's own clock, and nothing when it is the clock here", () => {
  const at = new Date("2026-12-08T12:00:00Z");
  assert.equal(thereAt("Pacific/Kiritimati", at), "Wed 02:00 in Kiritimati");
  assert.deepEqual([thereAt("", at), thereAt(undefined, at), thereAt(Intl.DateTimeFormat().resolvedOptions().timeZone, at)], ["", "", ""]);
});
