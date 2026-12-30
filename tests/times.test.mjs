import { test } from "node:test";
import assert from "node:assert/strict";
import { byLength, learned, leftIn, leftOf, long } from "../src/lib/life/times.ts";

const l = (key, words, tasks = 0, code = 0) => ({ key, words, tasks, code });
const course = (id, n) => ({ id, lessons: Array.from({ length: n }, (_, i) => l(`${id}#${i}`, 2000)) }); // 10 minutes each

test("before anything is finished the length alone speaks", () => {
  assert.equal(byLength(l("a#0", 2000, 2, 1)), 23);
  const by = learned([course("a", 3)], { read: [], time: {} });
  assert.deepEqual([by.from, by.of("a"), by.of("gone")], [0, 1, 1]);
});

test("the times learn from finished lessons, most of all in their own course", () => {
  const cs = [course("a", 20), course("b", 20)], read = [], time = {};
  for (let i = 0; i < 10; i++) { read.push(`a#${i}`); time[`a#${i}`] = 20; }
  const by = learned(cs, { read, time });
  assert.equal(by.from, 10);
  assert.ok(by.of("a") > 1.85 && by.of("a") < 2, String(by.of("a")));
  assert.ok(by.of("b") > 1.5 && by.of("b") <= by.of("a"));
  assert.ok(Math.abs(leftIn(cs[0], by.of("a"), { read, time }) - 10 * 10 * by.of("a")) < 0.001);
});

test("a lesson only pressed through, one left open and one not finished teach nothing wrong", () => {
  const cs = [course("a", 5)];
  assert.equal(learned(cs, { read: ["a#0", "a#1"], time: { "a#0": 0.5, "a#2": 40 } }).from, 0);
  assert.ok(learned(cs, { read: ["a#0"], time: { "a#0": 900 } }).of("a") < 2);
});

test("a lesson that was begun needs less", () => {
  assert.equal(leftOf(l("a#0", 2000), 1, { read: [], time: { "a#0": 4 } }), 6);
  assert.equal(leftOf(l("a#0", 2000), 1, { read: [], time: { "a#0": 40 } }), 1);
});

test("a time reads as a person says it", () => {
  assert.deepEqual([0, 7.4, 13, 62, 198, 840].map((m) => long(m)), ["1 min", "7 min", "15 min", "1 h", "3 h 20 min", "14 h"]);
  assert.equal(long(73, false), "1 h 13 min");
});
