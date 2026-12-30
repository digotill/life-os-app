// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { typedDay } from "../src/lib/typed-day.ts";

const wed = new Date(2026, 11, 23, 10); // Wednesday, 10:00
const read = (words, off, date) => { const t = typedDay(words, wed, off, date); return [t.text, t.date]; };

test("the day and the time of a typed to-do go to their places", () => {
  assert.deepEqual(read("call mum friday 18:00"), ["call mum 18:00", "2026-12-25"]);
  assert.deepEqual(read("friday at 6pm call mum"), ["call mum 18:00", "2026-12-25"]);
  assert.deepEqual(read("send the report by tomorrow"), ["send the report", "2026-12-24"]);
  assert.deepEqual(read("call mum the day after tomorrow 18:00"), ["call mum 18:00", "2026-12-25"]);
  assert.deepEqual(read("Exam: Final next wednesday"), ["Exam: Final", "2026-12-30"]);
  assert.deepEqual(read("post 9:30"), ["post 09:30", "2026-12-24"], "that time is over today");
  assert.deepEqual(read("post 11:30"), ["post 11:30", "2026-12-23"]);
  assert.deepEqual(read("friday 18:00-19:30 gym"), ["gym 18:00-19:30", "2026-12-25"]);
  assert.deepEqual(read("write the essay 15:00 for 45m"), ["write the essay 15:00-15:45", "2026-12-23"], "as the calendar writes it");
  assert.deepEqual(read("party friday 22:00-02:00"), ["party 22:00-02:00", "2026-12-25"], "it ends on another day, so it stays in the words");
  const t = typedDay("call mum friday 18:00", wed);
  assert.deepEqual([t.name, t.time, t.marks.map((m) => "call mum friday 18:00".slice(m.a, m.b))], ["call mum", "18:00", ["friday", "18:00"]]);
});

test("a date in the words is the day, and a day that is not read is not guessed", () => {
  assert.deepEqual(read("dentist 3 jan 9:30"), ["dentist 09:30", "2027-01-03"]);
  assert.deepEqual(read("dentist jan 3 at 9.30"), ["dentist 09:30", "2027-01-03"]);
  assert.deepEqual(read("pay rent 28/12"), ["pay rent", "2026-12-28"]);
  assert.deepEqual(read("gift by Friday 3rd of January 2028"), ["gift", "2028-01-03"]);
  for (const t of ["dentist 31 feb 9:30", "camp 3-5 jan 9:30", "gym every monday 9:30", "film friday the 13th 9:30"]) assert.equal(read(t)[1], "", t);
  assert.deepEqual(read("shop open 24/7"), ["shop open 24/7", ""]);
  assert.deepEqual(read("call jan 3pm")[0], "call jan 15:00");
  assert.deepEqual(read("dentist 3 jan 9:30", ["3 jan"]), ["dentist 3 jan 09:30", "2026-12-24"], "taken back it is only words");
});

test("words that only look like a day stay words", () => {
  for (const plain of ["buy milk", "friday", "tomorrow 18:00", "pay £3.50", "read Friday's notes", "problem sheet 7", "lunch 12.50", "version 3.12", "pay 12.50-14.50", "Good Friday lunch", "Black Friday sale", "read every friday"]) assert.deepEqual(read(plain), [plain, ""]);
  assert.deepEqual(read("black friday list", ["friday"]), ["black friday list", ""]);
  assert.deepEqual(read("black friday list monday", ["friday"]), ["black friday list", "2026-12-28"]);
  assert.deepEqual(read("call mum friday 18:00", ["18:00"]), ["call mum 18:00", "2026-12-25"], "the time stays where it was typed");
});

test("a day picked by hand wins", () => {
  assert.deepEqual(read("plan friday 18:00", [], "2027-01-04"), ["plan friday 18:00", "2027-01-04"]);
  assert.deepEqual(read("at 6pm call mum", [], "2027-01-04"), ["call mum 18:00", "2027-01-04"]);
  assert.equal(typedDay("call mum 18:00", wed, [], "", "2027-01-04").date, "2027-01-04", "a time alone is on the day of the page");
  assert.equal(typedDay("call mum friday", wed, [], "", "2027-01-04").date, "2026-12-25");
});

test("a short day beside a time, a date as the files write it and days ahead are read, and nobody guesses today for the rest", () => {
  for (const t of ["flight fri 14:30", "flight 14:30 fri", "fri 14:30 flight", "flight next fri at 2:30pm", "flight 2026-12-25 14:30", "flight 14:30 (2026-12-25)", "flight 25.12.2026 14:30", "flight in 2 days 14:30"])
    assert.deepEqual(read(t), ["flight 14:30", "2026-12-25"], t);
  assert.deepEqual(read("rent in a week 9am"), ["rent 09:00", "2026-12-30"]);
  for (const t of ["fri call mum 18:00", "gym every fri 18:00", "call mum next week 18:00", "call mum on the 1st 18:00", "good fri 18:00 mass"]) assert.equal(read(t)[1], "", t);
  for (const t of ["buy sun cream 18:00", "call mum 18:00 sat nav"]) assert.equal(read(t)[1], "2026-12-23", t);
  for (const t of ["buy sun cream", "ski mon ami", "done in 2 days", "friday!"]) assert.deepEqual(read(t), [t, ""]);
  assert.deepEqual(read("flight fri 14:30", ["fri"]), ["flight fri 14:30", ""], "taken back it is only a word");
});

test("no mark is left over where the day stood", () => {
  assert.deepEqual(read("tomorrow: call mum"), ["call mum", "2026-12-24"]);
  assert.deepEqual(read("call mum tomorrow!"), ["call mum!", "2026-12-24"]);
  assert.deepEqual(read("call mum tomorrow, then dad"), ["call mum, then dad", "2026-12-24"]);
});
