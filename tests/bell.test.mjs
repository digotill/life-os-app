import test from "node:test";
import assert from "node:assert/strict";
import { items, fresh, dismissed, earlier, missed, large, todoKey } from "../src/lib/shell/bell-logic.ts";

const at = (h, m = 0) => new Date(2026, 4, 12, h, m);
const base = (o) => ({ now: at(9), today: "2026-05-12", events: [], births: [], off: () => false, ...o });
const ago = (days) => at(9).getTime() - days * 864e5;
const kinds = (o) => items(base(o)).map((i) => i.kind);

const todo = (text, date, done = false) => ({ file: "todo.md", line: 1, raw: `- [ ] ${text}`, text, done, date });
const loud = (o) => items(base(o)).filter((i) => !i.calm).map((i) => i.kind);

test("what the day still holds stands there, and counts only when its hour has come", () => {
  const day = { reset: 5, habits: { left: ["Read", "Walk"], of: 3 }, journal: true, cleaning: 2 };
  assert.deepEqual(kinds({ ...day, now: at(9) }), ["reset", "habits", "cleaning"]);
  assert.deepEqual(loud({ ...day, now: at(9) }), ["reset"]);
  assert.deepEqual(loud({ ...day, now: at(20, 5) }), ["reset", "habits", "journal"]);
  assert.deepEqual(kinds({ ...day, now: at(20, 5) }).filter((k) => !["reset", "habits", "journal"].includes(k)), ["cleaning"]);
  assert.deepEqual(kinds({ now: at(21) }), [], "a day with nothing left is quiet");
});

test("to-dos of today and before come with their tick, five at most, and a ticked one stays while the bell is open", () => {
  const tasks = [todo("Later", "2026-05-13"), todo("Someday", null), todo("Rent", "2026-05-12"), todo("Bank", "2026-05-10"), todo("Done", "2026-05-12", true)];
  assert.deepEqual(items(base({ tasks })).map((i) => [i.title, i.sub, !!i.task]), [["Bank", "2 days ago", true], ["Rent", "Today", true]]);
  assert.deepEqual(items(base({ tasks, kept: [todoKey(tasks[4])] })).filter((i) => i.done).map((i) => i.title), ["Done"]);
  const many = Array.from({ length: 8 }, (_, i) => todo(`${i}`, "2026-05-12"));
  assert.deepEqual([items(base({ tasks: many })).length, items(base({ tasks: many })).at(-1).title], [6, "3 more to do"]);
  assert.deepEqual(items(base({ habits: { left: [], of: 2 }, kept: ["Read"] })).map((i) => [i.title, i.habits]), [["All habits done", ["Read"]]]);
});

test("a deadline, a trip, rain, free games and new versions", () => {
  assert.deepEqual([3, 5, 9].map((n) => loud({ deadline: { name: "Essay", date: `2026-05-${12 + n}`, href: "/plan" } }).length), [1, 0, 0]);
  assert.deepEqual([kinds({ trip: { name: "Lisbon", from: "2026-05-20" } }), kinds({ trip: { name: "Lisbon", from: "2026-06-20" } })], [["trip"], []]);
  const w = (code, h = 9) => items(base({ now: at(h), weather: { code, min: 2.4, max: 9 } })).map((i) => `${i.title}, ${i.sub}`);
  assert.deepEqual([w(63), w(75), w(1), w(63, 18)], [["Rain today, 2 to 9°"], ["Snow today, 2 to 9°"], [], []]);
  assert.deepEqual(items(base({ free: [{ title: "A", until: "2026-05-12" }, { title: "B", until: "2026-05-13" }, { title: "C", until: "2026-05-15" }] })).map((i) => [i.title, i.sub]), [["A is free", "Last day"], ["B is free", "Until tomorrow"]]);
  const apps = (doing, names) => items(base({ apps: { doing, names, ready: names } })).map((i) => [i.title, i.sub, i.all?.length]);
  assert.deepEqual([apps("Zoom", ["Zoom"]), apps("", ["Zoom"]), apps("", ["A", "B", "C", "D"]), apps("", [])], [[["Updating Zoom", "", undefined]], [["Zoom has a new version", "", 1]], [["4 apps have a new version", "A, B, C and more", 4]], []]);
});

test("an event is near in the hour before it, stands under Today before that, and tomorrow's first comes in the evening", () => {
  const e = (h, m, all_day = false, d = 12) => ({ id: "x", title: "Dentist", start: new Date(2026, 4, d, h, m).toISOString(), all_day });
  const of = (o) => items(base(o)).map((i) => [i.group, i.sub]);
  assert.deepEqual(of({ events: [e(9, 25)] }), [["now", "Starts in 25 min"]]);
  assert.deepEqual(of({ events: [e(9, 0)] }), [["now", "Starts now"]]);
  assert.deepEqual(of({ events: [e(15, 30), e(8, 30), e(0, 0, true)] }), [["today", "All day"], ["today", "15:30"]]);
  assert.deepEqual([of({ events: [e(9, 0, false, 13), e(11, 0, false, 13)] }), of({ now: at(20, 30), events: [e(9, 0, false, 13), e(11, 0, false, 13)] })], [[], [["today", "Tomorrow, 09:00"]]]);
});

test("the window says once what the pill left to it, and nothing old", () => {
  const s = (topic, at, here = true) => ({ topic, kind: "todo", title: topic, line: "", page: "", at, shown: true, here });
  const all = [s("c", 9000), s("b", 8000), s("p", 7000, false), s("a", 6000)];
  assert.deepEqual([large(all, 0, 9500)?.topic, large(all, 6000, 9500)?.topic, large(all, 9000, 9500), large(all, 0, 99_000)], ["a", "b", undefined, undefined]);
});

test("birthdays, a backup that fails for three days, and hidden pages", () => {
  assert.deepEqual(items(base({ births: [{ name: "Mum", days: 1, date: "2026-05-13" }, { name: "Sam", days: 2, date: "2026-05-14" }] })).map((i) => [i.sub, i.href]), [["Tomorrow", "/calendar/day/?day=2026-05-13"]]);
  assert.deepEqual([undefined, 0, ago(2), ago(3)].map((failed) => kinds({ failed }).length), [0, 0, 0, 1]);
  assert.deepEqual(items(base({ failed: ago(4) })).map((i) => [i.kind, i.sub]), [["backup", "Not for 4 days"]]);
  const mum = (page) => kinds({ births: [{ name: "Mum", days: 0, date: "2026-05-12" }], off: (h) => h.startsWith(page) });
  assert.deepEqual([mum("/calendar"), mum("/people")], [[], ["birthday"]], "a birthday goes with the calendar, and People hidden from before means nothing");
});

test("only what came in later is news, and the dismissed list stays short", () => {
  assert.deepEqual(fresh(null, ["a"]), []);
  assert.deepEqual(fresh(new Set(["a"]), ["a", "b"]), ["b"]);
  assert.deepEqual(dismissed(["a", "b"], "a"), ["b", "a"]);
  assert.equal(dismissed(Array.from({ length: 60 }, (_, i) => `${i}`), "x").length, 60);
});

test("Earlier lists today and yesterday once for each topic, and only what never showed counts", () => {
  const day = (d, h) => new Date(2026, 4, d, h).getTime();
  const s = (topic, at, shown = true) => ({ topic, kind: "event", title: topic, line: "", page: "", at, shown });
  const all = [s("focus", day(12, 8)), s("photos", day(12, 7), false), s("focus", day(11, 9)), s("late", day(11, 0), false), s("old", day(10, 23), false)];
  const list = earlier(all, at(9));
  assert.deepEqual(list.map((x) => x.topic), ["focus", "photos", "late"]);
  assert.equal(missed(list, 0), 2);
  assert.equal(missed(list, day(12, 6)), 1);
  assert.equal(missed(list, day(12, 8)), 0);
  assert.equal(earlier(Array.from({ length: 30 }, (_, i) => s(`${i}`, day(12, 8))), at(9)).length, 12);
});
