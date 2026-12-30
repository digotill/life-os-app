// Run: npm test.
process.env.TZ = "Europe/London";

import { test } from "node:test";
import assert from "node:assert/strict";
import { nextBirthday, upcomingBirthdays, withBirthdays, sinceSeen, countdown, nextTrip, upcomingTrips, runningTrip, tripDays, goingHome, notOnList, isPast, packed, onlyBirthday, lastList } from "../src/lib/life/life-logic.ts";

const t = "2026-12-19";

test("next birthday, turning age and days to go", () => {
  assert.deepEqual(nextBirthday("1965-12-28", t), { name: "", date: "2026-12-28", turning: 61, days: 9 });
  assert.equal(nextBirthday("1965-12-19", t).days, 0, "today counts");
  assert.deepEqual(nextBirthday("1990-12-18", t), { name: "", date: "2027-12-18", turning: 37, days: 364 });
  assert.equal(nextBirthday("03-02", t).turning, null);
  assert.equal(nextBirthday("03-02", t).date, "2027-03-02");
  assert.equal(nextBirthday("2000-02-29", t).date, "2027-02-28", "29 Feb in a normal year");
  assert.equal(nextBirthday("2000-02-29", "2027-12-01").date, "2028-02-29");
  assert.equal(nextBirthday("nonsense", t), null);
  assert.equal(nextBirthday("2026-12-28", t).turning, 0);
});

test("upcoming birthdays come soonest first", () => {
  const people = [{ name: "Mum", born: "1965-12-28" }, { name: "Sam", born: "" }, { name: "Nina", born: "01-05" }];
  assert.deepEqual(upcomingBirthdays(people, t).map((x) => [x.name, x.date, x.turning]), [["Mum", "2026-12-28", 61], ["Nina", "2027-01-05", null]]);
  assert.equal(upcomingBirthdays(people, t, 10).length, 1);
});

test("the birthdays of people.md join the calendar as *Name days, and the calendar's own birthdays are left out", () => {
  const own = [{ id: "a", title: "*mum", start: "2026-12-29" }, { id: "b", title: "*Dentist Dan", start: "2026-12-20" }, { id: "c", title: "Mum", start: "2026-12-29" }];
  const people = [{ name: "Mum", born: "1965-12-28" }, { name: "Leap", born: "02-29" }, { name: "Baby", born: "2027-03-01" }, { name: "Sam", born: "" }];
  const all = withBirthdays(own, people, 2026, 2027);
  assert.deepEqual(all.map((e) => `${e.title} ${e.start}`), [
    "Mum 2026-12-29",
    "*Mum 2026-12-28", "*Leap 2026-02-28",
    "*Mum 2027-12-28", "*Leap 2027-02-28",
  ]);
  assert.equal(withBirthdays(own, [], 2026, 2027).length, 3); // nobody in people.md yet: the calendar's still show
  assert.deepEqual([all[1].end, all[1].all_day, all[1].calendar_id, all[1].turning, all[2].turning], ["2026-12-29", true, "people", 61, null]);
});

test("seen says how long ago, from two weeks on", () => {
  assert.equal(sinceSeen("2026-12-06", t), ""); // 13 days: the date says it
  assert.equal(sinceSeen("2026-12-05", t), ", 2 weeks ago");
  assert.equal(sinceSeen("2026-09-19", t), ", 3 months ago");
  assert.equal(sinceSeen("2023-01-01", t), ", 3 years ago");
  assert.equal(sinceSeen("2025-03-01", "2027-03-01"), ", 2 years ago", "no 29 February between them");
  assert.equal(sinceSeen("", t), "");
});

test("trips", () => {
  const trips = [{ from: "2026-12-01", to: "2026-12-05" }, { from: "2027-01-06", to: "2027-01-09" }, { from: "2026-12-18", to: "2026-12-20" }, { from: "", to: "" }];
  assert.equal(isPast(trips[0], t), true);
  assert.equal(isPast(trips[2], t), false, "under way");
  assert.equal(isPast(trips[3], t), false);
  assert.deepEqual(upcomingTrips(trips, t), [trips[1], trips[3]], "only trips that have not started");
  assert.equal(countdown(trips[1], t), 18);
  assert.equal(countdown(trips[2], t), null);
  assert.equal(countdown(trips[3], t), null);
  assert.equal(nextTrip([trips[0], trips[2], trips[1]], t), trips[1]);
  assert.equal(runningTrip(trips, t), trips[2]);
  assert.equal(runningTrip(trips, "2026-12-18"), trips[2], "the first day counts");
  assert.equal(runningTrip(trips, "2026-12-20"), trips[2], "the last day counts");
  assert.equal(runningTrip(trips, "2026-12-21"), undefined);
  assert.deepEqual(packed([{ done: true }, { done: false }, { done: true }]), { done: 2, of: 3 });
});

test("a running trip: the day, the days left and what to bring back", () => {
  const brazil = { from: "2026-12-20", to: "2027-01-12" };
  assert.deepEqual(tripDays(brazil, "2026-12-22"), { day: 3, of: 24, left: 21 });
  assert.deepEqual(tripDays(brazil, "2027-01-12"), { day: 24, of: 24, left: 0 });
  assert.deepEqual(tripDays({ from: "2027-03-27", to: "2027-03-30" }, "2027-03-29"), { day: 3, of: 4, left: 1 }, "over the clock change");
  const home = (from, to, days) => days.map((d) => goingHome({ from, to }, d));
  assert.deepEqual(home("2026-12-04", "2026-12-06", ["2026-12-04", "2026-12-05", "2026-12-06"]), [false, true, true], "never on the first day of a weekend");
  assert.deepEqual(home("2026-12-04", "2026-12-04", ["2026-12-04"]), [false]);
  assert.deepEqual(home("2026-12-01", "2026-12-14", ["2026-12-12", "2026-12-13"]), [false, true]);
  const packing = [{ text: "Passport", done: true }, { text: "Charger", done: true }, { text: "Charger", done: true }, { text: "Hat", done: false }];
  assert.deepEqual(notOnList(packing, [{ text: "passport" }]), ["Charger"]);
  assert.deepEqual(notOnList([], []), []);
});

test("a line that says no more than a birthday can go whole", () => {
  const p = (raw, relation, born, note = "") => ({ raw, relation, born, note });
  for (const x of [p("- Ana · born 1990-05-04", "", "1990-05-04"), p("- Ana · Friend · born 05-04", "Friend", "05-04"), p("- Ana", "", "")]) assert.ok(onlyBirthday(x), x.raw);
  for (const x of [p("- Ana · born 05-04 · gift: tea", "", "05-04"), p("- Ana · Friend · born 05-04 · seen 2026-12-01", "Friend", "05-04"), p("- Ana · Friend · born 05-04 · likes tea", "Friend", "05-04"),
    p("- Ana · born 3 March", "", ""), p("- Ana · born 05-04", "", "05-04", "Met in Porto")]) assert.ok(!onlyBirthday(x), x.raw + x.note);
});

test("a line with gift ideas says more than a birthday", () => {
  const p = { raw: "- Ana · born 05-04", relation: "", born: "05-04", note: "" };
  assert.ok(onlyBirthday({ ...p, gifts: [] }) && !onlyBirthday({ ...p, gifts: [{ text: "tea", done: false }] }));
});

test("a new packing list starts from the last trip before it, else from the first after it", () => {
  const t = (file, from, packing = 1) => ({ file, from, to: from, packing: Array(packing).fill({}) });
  const trips = [t("rome", ""), t("old", "2026-03-01"), t("cornwall", "2026-09-15"), t("empty", "2026-11-01", 0), t("lisbon", "2027-01-10"), t("kyoto", "2027-04-01")];
  const from = (file, list = trips) => lastList(list, list.find((x) => x.file === file), "2026-12-23")?.file;
  assert.equal(from("kyoto"), "lisbon");
  assert.equal(from("lisbon"), "cornwall", "a trip with no list is passed over");
  assert.equal(from("rome"), "cornwall", "without dates it starts today");
  assert.equal(from("old"), "cornwall", "nothing before it");
  assert.equal(from("old", [trips[1]]), undefined);
});

test("two people with one name have a birthday each", () => {
  const all = withBirthdays([], [{ name: "Sam", born: "1990-05-01" }, { name: "Sam", born: "1990-05-01" }], 2026, 2026);
  assert.deepEqual([all.length, new Set(all.map((e) => e.id)).size], [2, 2]);
});
