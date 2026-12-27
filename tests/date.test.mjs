process.env.TZ = "Europe/London";
import test from "node:test";
import assert from "node:assert/strict";
import { bareDay, cardDay, pastDay, readDay, prettyDay, wrongDay } from "../src/lib/ui/date.ts";

test("readDay takes the ways a date is typed and refuses the rest", () => {
  const now = new Date(2026, 11, 22);
  for (const t of ["2027-01-07", "7/1/27", "7.1.2027", "7 Jan 2027", "7 january 2027"]) assert.equal(readDay(t, now), "2027-01-07", t);
  for (const [t, v] of [["7 Jan", "2027-01-07"], ["7/6", "2027-06-07"], ["7 Nov", "2026-11-07"], ["31 Dec", "2026-12-31"]]) assert.equal(readDay(t, now), v, t); // typed in December, January is the one to come
  assert.equal(readDay("20 Dec", new Date(2026, 0, 5)), "2026-12-20");
  assert.equal(readDay("Thu 7 Jan 2027", now), "2027-01-07", "as the event card writes it");
  assert.equal(readDay("29 Feb", now), "2028-02-29", "the next one there is, for a birthday typed with no year");
  assert.equal(readDay("29 Feb 2027", now), null);
  assert.equal(readDay("", now), "");
  for (const t of ["31/2", "7 foo 2027", "soon"]) assert.equal(readDay(t, now), null, t);
  assert.equal(readDay(prettyDay("2027-01-07"), now), "2027-01-07");
});
test("a birthday typed with no year has none", () => {
  for (const t of ["28 Dec", "28/12", " 3 march ", "Dec 28", "28th Dec", "march 3rd", "Wed 23 Dec"]) assert.ok(bareDay(t), t);
  for (const t of ["28 Dec 1965", "28/12/65", "1965-12-28", "", "Mon 28 Dec 1965", "Dec 28, 1965", "today", "friday"]) assert.ok(!bareDay(t), t);
});
test("a day is typed in words too, and words that are no day say why", () => {
  const now = new Date(2026, 11, 22); // a Tuesday
  for (const [t, v] of [["today", "2026-12-22"], ["Tomorrow", "2026-12-23"], ["friday", "2026-12-25"], ["tue", "2026-12-22"], ["Jan 7", "2027-01-07"], ["january 7th, 2028", "2028-01-07"], ["7th Jan", "2027-01-07"]]) assert.equal(readDay(t, now), v, t);
  for (const t of ["31/2", "next week", "monkey", "32 Dec"]) assert.match(wrongDay(t, "", now), /no date/, t);
  assert.match(wrongDay("3 Jan", "2027-01-10", now), /first day here is 10 Jan 2027/);
  for (const t of ["", "10 Jan", "12 Jan"]) assert.equal(wrongDay(t, "2027-01-10", now), "", t);
});

test("the event card says a year only when the day alone would be read as another one", () => {
  const now = new Date(2026, 11, 27);
  assert.equal(cardDay("2026-12-28", now), "Mon 28 Dec");
  assert.equal(cardDay("2027-01-01", now), "Fri 1 Jan");
  for (const v of ["2027-01-30", "2027-08-03", "2028-01-03", "2026-12-24", "2026-01-03"]) assert.equal(readDay(cardDay(v, now), now), v, cardDay(v, now));
});

test("the day of a photo is never one to come", () => {
  const jan = new Date(2027, 0, 3);
  assert.deepEqual(["2027-12-28", "2027-01-03", "2028-02-29", "2025-05-01"].map((d) => pastDay(d, jan)), ["2026-12-28", "2027-01-03", "2024-02-29", "2025-05-01"]);
});
