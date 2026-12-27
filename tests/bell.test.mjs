import test from "node:test";
import assert from "node:assert/strict";
import { items, fresh, dismissed, earlier, missed, onPill, called, canWait } from "../src/lib/shell/bell-logic.ts";

const at = (h, m = 0) => new Date(2026, 4, 12, h, m);
const base = (o) => ({ now: at(9), today: "2026-05-12", events: [], journalToday: false, habitsLeft: [], births: [], backup: at(9).getTime(), backupKnown: true, off: () => false, ...o });
const kinds = (o) => items(base(o)).map((i) => i.kind);

test("the evening asks for the journal and the habits, the day does not", () => {
  assert.deepEqual(kinds({ habitsLeft: ["Read"] }), []);
  assert.deepEqual(kinds({ now: at(18), backup: at(18).getTime(), habitsLeft: ["Read"] }), ["journal", "habits"]);
  assert.deepEqual(kinds({ now: at(18), backup: at(18).getTime(), journalToday: true }), []);
  assert.equal(items(base({ now: at(19), habitsLeft: ["a", "b", "c", "d"], journalToday: true }))[0].sub, "a, b, c and 1 more");
});

test("an event shows in the hour before it starts", () => {
  const e = (h, m, all_day = false) => ({ id: "x", title: "Dentist", start: at(h, m).toISOString(), all_day });
  assert.equal(items(base({ events: [e(9, 25)] }))[0].sub, "Starts in 25 min");
  assert.equal(items(base({ events: [e(9, 0)] }))[0].sub, "Starts now");
  assert.deepEqual(kinds({ events: [e(10, 30), e(8, 30), e(9, 10, true)] }), []);
});

test("the setup waits in the bell until nothing of it is left", () => {
  const [i] = items(base({ setup: ["Add a goal", "Set the money plan"] }));
  assert.deepEqual([i.kind, i.title, i.sub, i.href], ["setup", "Setup, 2 left", "Add a goal", "/settings/start"]);
  assert.notEqual(i.key, items(base({ setup: ["Set the money plan"] }))[0].key, "a step done makes a new line");
  assert.deepEqual(kinds({ setup: [] }), []);
});

test("birthdays, an old backup and hidden pages", () => {
  assert.deepEqual(items(base({ births: [{ name: "Mum", days: 1, date: "2026-05-13" }, { name: "Sam", days: 2, date: "2026-05-14" }] })).map((i) => [i.sub, i.href]), [["Tomorrow", "/calendar/day/?day=2026-05-13"]]);
  assert.deepEqual(kinds({ backup: at(9).getTime() - 15 * 864e5 }), ["backup"]);
  assert.deepEqual(kinds({ backup: null }), ["backup"]);
  assert.deepEqual(kinds({ backup: null, backupKnown: false }), []);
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

test("the bell pops up only for what the pill does not say", () => {
  assert.equal(onPill("script OneDrive a.ps1 12", {}), true);
  assert.equal(onPill("event 1 2026-05-12", { event: false }), false);
  assert.equal(onPill("birthday Sam 2026-05-12 0", { event: false }), true);
  assert.equal(onPill("journal 2026-05-12", {}), false);
});

test("what can wait comes at 9, 14 and 20, an event at once", () => {
  const at = (h, m = 0, d = 23) => new Date(2026, 11, d, h, m);
  assert.ok(called(at(8, 59), at(9)));
  assert.ok(!called(at(9), at(9, 1)), "once for each call");
  assert.ok(called(at(18), at(20, 30)), "the window was hidden at 20:00");
  assert.ok(called(at(20, 5, 22), at(9, 10)), "the first look of a new day");
  assert.ok(!called(at(15), at(19, 59)));
  assert.deepEqual(["event a 1", "journal 2026-12-23", "backup none 1", "script x y z"].filter(canWait), ["journal 2026-12-23", "backup none 1", "script x y z"]);
});
