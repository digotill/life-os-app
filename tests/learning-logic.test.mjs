// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { inline, resume, setPlace, filterLessons, readCount, inSection } from "../src/lib/life/learning-logic.ts";

test("inline text: plain, code and bold", () => {
  assert.deepEqual(inline("a `b` **c** d"), [{ k: "t", s: "a " }, { k: "c", s: "b" }, { k: "t", s: " " }, { k: "b", kids: [{ k: "t", s: "c" }] }, { k: "t", s: " d" }]);
  assert.deepEqual(inline(""), []);
});

test("inline text: html stays text, bold may hold code, code keeps stars", () => {
  assert.deepEqual(inline("<b onclick=x>&"), [{ k: "t", s: "<b onclick=x>&" }]);
  assert.deepEqual(inline("`<script>`"), [{ k: "c", s: "<script>" }]);
  assert.deepEqual(inline("**run `go`**"), [{ k: "b", kids: [{ k: "t", s: "run " }, { k: "c", s: "go" }] }]);
  assert.deepEqual(inline("`a**b**c`"), [{ k: "c", s: "a**b**c" }]);
  assert.deepEqual(inline("2 ** 3 and `x"), [{ k: "t", s: "2 ** 3 and `x" }]);
});

const h = (key, en = key) => ({ key, id: "1", title: "Título", en, video: "", tasks: 0 });
const course = { id: "client", name: "Client", lessons: [h("a#0", "OBS tutorial"), h("a#1"), h("a#2")] };

test("resume goes to last, then first unread, then first", () => {
  assert.equal(resume(course, { read: [], answers: [], last: { client: "a#2" } }).key, "a#2");
  assert.equal(resume(course, { read: ["a#0"], answers: [], last: {} }).key, "a#1");
  assert.equal(resume(course, { read: ["a#0", "a#1", "a#2"], answers: [], last: {} }).key, "a#0");
  assert.equal(resume(course, { read: ["a#1"], answers: [], last: { client: "a#1" } }).key, "a#2", "a read lesson gives way to the next one");
  assert.equal(resume(course, { read: ["a#2"], answers: [], last: { client: "a#2" } }).key, "a#0", "then to what was passed over");
  assert.equal(readCount(course, { read: ["a#1", "x#9"], answers: [], last: {} }), 1);
});

test("filter matches english title, portuguese title and id", () => {
  assert.equal(filterLessons(course.lessons, " obs ").length, 1);
  assert.equal(filterLessons(course.lessons, "título").length, 3);
  assert.equal(filterLessons(course.lessons, "").length, 3);
});

import { outputLines, mdBlocks } from "../src/lib/life/learning-logic.ts";

test("output lines: PASS, FAIL, errors and plain print lines", () => {
  assert.deepEqual(outputLines("hi\nPASS a\nFAIL b: expected 1, got 2\nERROR boom\nCOMPILE ERROR\n").map((l) => l.kind), ["plain", "pass", "fail", "fail", "fail"]);
  assert.deepEqual(outputLines(""), []);
});

test("review markdown: headings, lists, code, paragraphs", () => {
  assert.deepEqual(mdBlocks("## Correctness\nLine one\nline two\n\n- a\n- b\n1. x\n\n```\nfoo()\n```"),
    [{ h: "Correctness" }, { p: "Line one line two" }, { ul: ["a", "b"] }, { ol: ["x"] }, { code: "foo()" }]);
  assert.deepEqual(mdBlocks("1. a\n2. b\n```\nx\n```\n3. c\n4. d"), [{ ol: ["a", "b"] }, { code: "x" }, { ol: ["c", "d"], start: 3 }]);
});

test("sections: courses split by section", () => {
  const cs = [{ ...course, section: "work" }, { ...course, id: "lua", section: "coding" }, { ...course, id: "abc107", section: "uni" }];
  assert.deepEqual(inSection(cs, "uni").map((c) => c.id), ["abc107"]);
  assert.equal(inSection(cs, "coding").length, 1);
});

test("the place in a lesson: kept while reading, gone at the top or at the end, for the last 60 lessons", () => {
  assert.deepEqual(setPlace({ a: 3 }, "b", 7), { a: 3, b: 7 });
  assert.deepEqual(setPlace({ a: 3, b: 7 }, "a", 0), { b: 7 });
  assert.deepEqual(setPlace({ a: 3 }, "a", -1), {});
  const many = Object.fromEntries(Array.from({ length: 60 }, (_, i) => ["k" + i, 1]));
  const next = setPlace(many, "new", 2);
  assert.equal(Object.keys(next).length, 60);
  assert.ok(!("k0" in next) && next.new === 2);
});
