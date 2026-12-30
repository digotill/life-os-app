// Plan > Clock: the words and numbers of alarms and timers (src/lib/alarms/logic.ts), and what the one field reads.
import test from "node:test";
import assert from "node:assert/strict";
import { alarmWords, clockOf, dayWord, daysWord, dueOf, known, leftOf, parts, rings, sameWant, short, timerWords, typed, until, FRESH } from "../src/lib/alarms/logic.ts";
import { acts, said } from "../src/lib/shell/do-logic.ts";

test("an alarm for 6:15 rings three times before", () => {
  assert.deepEqual(rings("06:15", 3, 5), ["06:00", "06:05", "06:10", "06:15"]);
  assert.deepEqual(rings("06:15", 0, 5), ["06:15"]);
  assert.deepEqual(rings("00:05", 2, 10), ["23:45", "23:55", "00:05"]); // over midnight
});

test("times and lengths read as a clock", () => {
  assert.deepEqual(parts(3725), [1, 2, 5]);
  assert.equal(clockOf(249), "4:09");
  assert.equal(clockOf(3849), "1:04:09");
  assert.deepEqual([600, 5400, 45, 3661].map(short), ["10 min", "1 h 30 min", "45 s", "1 h 1 min 1 s"]);
  const now = +new Date(2026, 11, 28, 22, 0); // a Monday
  assert.equal(until(now + 440 * 60_000, now), "in 7 h 20 min");
  assert.equal(until(now + 1500 * 60_000, now), "in 1 day 1 h");
  assert.equal(until(now + 5000, now), "in 1 min");
  assert.equal(dayWord(+new Date(2026, 11, 29, 6), now), "Tomorrow");
  assert.equal(dayWord(+new Date(2027, 0, 1, 6), now), "Friday");
});

test("the days say what they are", () => {
  assert.equal(daysWord([0, 1, 2, 3, 4]), "Mon to Fri");
  assert.equal(daysWord([6, 5]), "Weekends");
  assert.equal(daysWord([0, 1, 2, 3, 4, 5, 6]), "Every day");
  assert.equal(daysWord([2, 0]), "Mon, Wed");
});

test("the next time of what is being written", () => {
  const now = +new Date(2026, 11, 28, 22, 0);
  assert.equal(dueOf({ ...FRESH, time: "06:15" }, now), +new Date(2026, 11, 29, 6, 15));
  assert.equal(dueOf({ ...FRESH, time: "22:00", days: [0] }, now), +new Date(2027, 0, 4, 22, 0)); // this very minute has passed
  assert.ok(sameWant({ ...FRESH }, { ...FRESH, extra: 1 }));
});

test("a paused timer keeps what is left", () => {
  assert.equal(leftOf({ name: "Timer", secs: 600, ends: null, left: 90 }, 0), 90);
  assert.equal(leftOf({ name: "Timer", secs: 600, ends: 10_400, left: 0 }, 1000), 10);
  assert.equal(leftOf({ name: "Timer", secs: 600, ends: 900, left: 0 }, 1000), 0);
  assert.equal(typed("75", 59), 59);
  assert.equal(typed("x7", 59), 7);
});

test("the one field starts timers and sets alarms", () => {
  assert.deepEqual(["timer 10 minutes", "timer 1h 30m", "set a timer for 90 seconds", "10 minute timer", "timer 5", "timer 1 hour and 5 min"].map(timerWords), [600, 5400, 90, 600, 300, 3900]);
  for (const q of ["timer", "timer blue", "egg timer", "buy a timer", "timer 0"]) assert.equal(timerWords(q), null, q);
  assert.deepEqual(alarmWords("alarm 6:15"), { time: "06:15", name: "" });
  assert.deepEqual(alarmWords("wake me up at 7"), { time: "07:00", name: "Wake up" });
  assert.deepEqual(alarmWords("set an alarm for 7pm for gym"), { time: "19:00", name: "gym" });
  for (const q of ["alarm", "alarm 25:00", "alarm clock", "alarm 13pm"]) assert.equal(alarmWords(q), null, q);
  const label = (q) => acts(said(q), null, new Date()).list.map((a) => a.label);
  assert.deepEqual(label("timer 10 min"), ["Start a timer, 10 min"]);
  assert.deepEqual(label("alarm 6:15"), ["Set an alarm for 06:15"]);
});

test("an alarm keeps its id when one above it goes, and when its own words change", () => {
  const read = (...raws) => raws.map((raw, i) => ({ raw, line: i + 4 }));
  const a = known([], read("6:15", "9:00", "22:30"));
  const b = known(a, read("9:00", "22:30"));
  assert.deepEqual(b.map((x) => x.id), [a[1].id, a[2].id]);
  const c = known(b, read("9:05", "22:30", "7:00"));
  assert.deepEqual(c.slice(0, 2).map((x) => x.id), [a[1].id, a[2].id]);
  assert.ok(!a.some((x) => x.id === c[2].id));
  const two = known([], read("7:00", "7:00"));
  assert.notEqual(two[0].id, two[1].id);
});
