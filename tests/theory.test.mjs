// The driving theory course: its data holds together, and the rounds and the mock test pick what they should. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { clock, goesOn, known, mistakes, mix, newTest, OFFICIAL, passed, pointsOf, round, ticked, topicOf, when } from "../src/lib/life/theory/theory.ts";

const read = (f) => JSON.parse(fs.readFileSync(new URL(`../src/lib/life/theory/${f}`, import.meta.url), "utf8"));
const lessons = read("lessons.json"), { questions, cases } = read("questions.json"), names = read("topics.json");
const seeded = (n) => () => (n = (n * 16807) % 2147483647) / 2147483647;

test("every question has a lesson, four answers, a reason, a source and its picture", () => {
  const ids = new Set(lessons.map((l) => l.id)), pics = new Set(fs.readdirSync(new URL("../static/theory/", import.meta.url)));
  const all = [...questions, ...cases.flatMap((c) => c.questions)];
  assert.equal(new Set(all.map((q) => q.id)).size, all.length);
  for (const q of all) {
    assert.ok(ids.has(q.lesson) && names[topicOf(q.lesson)], q.id);
    assert.equal(new Set(q.options).size, 4, q.id);
    assert.ok(q.why && q.src && q.url.startsWith("https://"), q.id);
    if (q.pic) assert.ok(pics.has(q.pic), `${q.id}: ${q.pic}`);
  }
  for (const l of lessons) {
    assert.ok(questions.filter((q) => q.lesson === l.id).length >= 10 && l.sources.length, l.id);
    for (const p of l.body.flatMap((b) => b.pics ?? [])) assert.ok(pics.has(p.src), `${l.id}: ${p.src}`);
  }
  for (const c of cases) assert.equal(c.questions.length, 3, c.id);
});

test("a mock test has 50 questions, every official topic three or four times, and one story", () => {
  for (let n = 1; n < 20; n++) {
    const s = newTest(questions, cases, seeded(n * 7)), by = new Map(questions.map((q) => [q.id, q]));
    assert.equal(new Set(s.ids).size, 50);
    const first = s.ids.slice(0, 47).map((id) => topicOf(by.get(id).lesson));
    for (const t of OFFICIAL) assert.ok([3, 4].includes(first.filter((x) => t.includes(x)).length), t.join());
    assert.deepEqual(s.ids.slice(47), cases.find((c) => c.id === s.story).questions.map((q) => q.id));
    assert.equal(goesOn(JSON.stringify({ ...s, flags: s.flags.map(() => true) }), questions, cases), null, "nothing was answered: there is nothing to go on with");
    s.picks[n] = 0;
    assert.deepEqual(goesOn(JSON.stringify(s), questions, cases), s);
    assert.equal(goesOn(JSON.stringify({ ...s, ids: ["gone", ...s.ids.slice(1)] }), questions, cases), null);
  }
  for (const bad of [null, "x", "{}", "null"]) assert.equal(goesOn(bad, questions, cases), null);
});

test("points count the first option, wherever it stands", () => {
  const s = newTest(questions, cases, seeded(5));
  s.picks = s.picks.map((_, i) => (i < 43 ? 0 : i < 48 ? 2 : null));
  assert.equal(pointsOf(s), 43);
  assert.ok(passed({ kind: "mock", points: 43, of: 50, seconds: 1 }) && !passed({ kind: "mock", points: 42, of: 50, seconds: 1 }));
  assert.ok(passed({ kind: "hazard", points: 39, of: 65, seconds: null }) && !passed({ kind: "hazard", points: 38, of: 65, seconds: null }));
  assert.deepEqual([...mix(questions[0], seeded(3))].sort(), [0, 1, 2, 3]);
});

test("a round takes the wrong ones first, then the new ones", () => {
  const qs = questions.slice(0, 30), a = Object.fromEntries(qs.map((q, i) => [q.id, i < 5 ? "+-" : i < 15 ? "-+" : ""]).filter(([, v]) => v));
  const r = round(qs, a, 20, seeded(9)).map((q) => q.id);
  assert.equal(r.length, 20);
  for (const q of [...qs.slice(0, 5), ...qs.slice(15)]) assert.ok(r.includes(q.id));
  assert.ok(known(a, qs[6].id) && !known(a, qs[0].id) && !known(a, qs[20].id));
});

test("my mistakes asks what is due first, then what was wrong, then says when", () => {
  const qs = questions.slice(0, 4), [a, b, c] = qs.map((q) => q.id), day = (due) => ({ due, days: 3, ease: 2.5 });
  const ask = (answers, again) => { const m = mistakes(qs, answers, again, "2026-12-27"); return [m.qs.map((q) => q.id), m.says]; };
  assert.deepEqual(ask({ [a]: "-+", [b]: "-", [c]: "-" }, { [a]: day("2026-12-27"), [b]: day("2026-12-26"), [c]: day("2026-12-28") }), [[a, b], "2 to see again today"]);
  assert.deepEqual(ask({ [a]: "-+", [c]: "-" }, { [a]: day("2026-12-30"), [c]: day("2026-12-28") }), [[c], "1 to get right"]);
  assert.deepEqual(ask({ [a]: "-+" }, { [a]: day("2026-12-30"), [b]: day("2027-01-02") }), [[], "The next one comes on 30 Dec"]);
  assert.deepEqual(ask({}, {}), [[], "None now"]);
});

test("times read well", () => assert.deepEqual([clock(3420), clock(61.9), when("2026-12-23 20:40"), when("2026-12-23"), when("typed")], ["57:00", "1:01", "23 Dec, 20:40", "23 Dec", "typed"]));

test("a laptop that slept does not end a mock test", () => {
  assert.equal(ticked(100, 1500), 98.5);
  assert.equal(ticked(3000, 2 * 3600_000), 2999);
  assert.equal(ticked(3000, 60_000), 2940);
  assert.equal(ticked(0.5, 1000), 0);
});
