import { test } from "node:test";
import assert from "node:assert/strict";
import { nothing, pageOf, paragraphs, pieces, placeIn, spread, writable } from "../src/lib/mind/look-logic.ts";

const none = { look: null, habits: [], events: [], photos: [], tasks: [], focus: [], gym: [] };
const at = (h, m = 0) => new Date(2026, 11, 24, h, m);

test("only today can be written, and until 04:00 the day before it too", () => {
  for (const h of [0, 3]) assert.equal(writable("2026-12-23", at(h, 59)), true, `${h}:59`);
  assert.equal(writable("2026-12-23", at(4)), false);
  assert.equal(writable("2026-12-22", at(0)), false, "two days before is over");
  assert.equal(writable("2026-12-24", at(0)) && writable("2026-12-24", at(23)), true);
  assert.equal(writable("2026-12-31", new Date(2027, 0, 1, 1)), true, "over New Year");
});

test("a day holds each thing once, and only its own", () => {
  const ev = (id, title, start, end, all_day = false) => ({ id, calendar_id: "a", title, start, end, all_day });
  const photo = (name, mtime = 0, path = `x/${name}.jpg`) => ({ name, game: "2026-12", mtime, path, thumb: "t" });
  const p = pieces("2026-12-20", {
    ...none,
    look: { top: ["Run"], done: ["run", "Post the letter "], cooked: ["Soup", "soup"] }, habits: ["Read"],
    tasks: [{ text: "Ticked later", done: true, date: "2026-12-20" }],
    focus: [{ date: "2026-12-20", minutes: 25, what: "Essay" }, { date: "2026-12-20", minutes: 50, what: "" }, { date: "2026-12-20", minutes: 30, what: "Essay" }, { date: "2026-12-19", minutes: 99, what: "" }],
    gym: [{ date: "2026-12-20", routine: "", exercises: [{ name: "Squat", sets: [1, 2] }, { name: "Row", sets: [1] }] }, { date: "2026-12-21", routine: "Push", exercises: [] }],
    events: [
      ev("1", "Dinner", "2026-12-20T19:00:00", "2026-12-20T21:00:00"), ev("2", "Market", "2026-12-20", "2026-12-21", true), ev("3", "- Term one", "2026-10-01", "2026-12-31", true),
      ev("4", "Night train", "2026-12-19T22:00:00", "2026-12-20T00:00:00"), ev("5", "Tomorrow", "2026-12-21", "2026-12-22", true),
    ],
    photos: [photo("IMG_20261220_1", 2), photo("IMG_20261221_1"), photo("IMG_1", new Date(2026, 11, 20, 9).getTime()), photo("IMG_20261220_2", 1, "x/_private/a.jpg")],
  });
  assert.deepEqual(p.done, ["Run", "Post the letter"], "a to-do that was ticked on another day stays there");
  assert.deepEqual([p.cooked, p.habits], [["Soup"], ["Read"]]);
  assert.deepEqual(p.focus, { minutes: 105, parts: [{ what: "Essay", minutes: 55 }, { what: "", minutes: 50 }] });
  assert.deepEqual(p.gym, [{ name: "A free session", exercises: ["Squat", "Row"], sets: 3 }]);
  assert.deepEqual(p.events.map((e) => [e.time, e.title]), [["All day", "Market"], ["19:00", "Dinner"]], "no period, and nothing that ended at midnight");
  assert.deepEqual([p.photos.n, p.photos.shown.map((f) => f.name)], [2, ["IMG_20261220_1", "IMG_1"]]);
  assert.equal(nothing(p), false);
});

test("a day from before the ticks were written down tells what was planned for it and done", () => {
  const tasks = [{ text: "Book the hall", done: true, date: "2026-12-01" }, { text: "Still open", done: false, date: "2026-12-01" }];
  assert.deepEqual(pieces("2026-12-01", { ...none, tasks }).done, ["Book the hall"]);
  assert.deepEqual(pieces("2026-12-01", { ...none, look: { top: [], done: null, cooked: [] }, tasks }).done, ["Book the hall"]);
  assert.equal(nothing(pieces("2026-12-01", { ...none, look: { top: [], done: [], cooked: [] }, tasks })), true, "written down, and nothing was ticked");
});

test("a page of the book: its paragraphs, its lists and its number", () => {
  assert.deepEqual(paragraphs("One.\r\n\n  Two.\n- three\n-4 degrees\n"), [{ text: "One.", item: false }, { text: "Two.", item: false }, { text: "three", item: true }, { text: "-4 degrees", item: false }]);
  assert.deepEqual([pageOf("2026-01-01"), pageOf("2026-12-31"), pageOf("2028-12-31")], [1, 365, 366]);
  assert.deepEqual(spread([1, 2, 3], 6), [1, 2, 3]);
  assert.deepEqual(spread(Array.from({ length: 11 }, (_, i) => i), 6), [0, 2, 4, 6, 8, 10]);
});

test("a press on a word puts the cursor at that word of the text", () => {
  const text = "  First line\n\n- milk\n*  tea \n\nLast";
  const after = (i, n) => text.slice(placeIn(text, i, n));
  assert.equal(after(0, 6).split("\n")[0], "line");
  assert.equal(after(1, 0).split("\n")[0], "milk");
  assert.equal(after(2, 1).split("\n")[0], "ea ");
  assert.equal(after(3, Infinity), "", "beside the words: the end of the line");
  assert.equal(placeIn(text, 9, 0), text.length);
  assert.equal(placeIn("", 0, 3), 0);
});
