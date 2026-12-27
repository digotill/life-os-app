import { test } from "node:test";
import assert from "node:assert/strict";
import { hrefOf, inBox, markOf } from "../src/lib/mind/ask-logic.ts";

const p = (file, route, o = {}) => ({ file, route, title: "", find: "", ...o });

test("a passage opens its own place on the page", () => {
  assert.equal(hrefOf(p("journal/2026-12-01.md", "/journal")), "/journal?day=2026-12-01");
  assert.equal(hrefOf(p("notes/Q&A é.md", "/notes")), "/notes?note=Q%26A%20%C3%A9");
  assert.equal(hrefOf(p("people/Maya.md", "/people", { title: "Maya" })), "/people?person=Maya");
  assert.equal(hrefOf(p("people.md", "/people", { find: "Mum" })), "/people?person=Mum");
  assert.equal(hrefOf(p("trips/Lisbon.md", "/plan/travel")), "/plan/travel?trip=trips%2FLisbon.md");
  assert.equal(hrefOf(p("goals/Run.md", "/plan/goals")), "/plan/goals?goal=goals%2FRun.md");
  assert.equal(hrefOf(p("learning", "/learning", { find: "cpp-1-01#0" })), "/learning?lesson=cpp-1-01%230");
  assert.equal(markOf(p("learning", "", { find: "cpp-1-01#0" })), "");
});

test("other lines and things put away open the page only", () => {
  assert.equal(hrefOf(p("todo.md", "/plan/todo")), "/plan/todo");
  assert.equal(hrefOf(p("notes/archive/Old.md", "/notes")), "/notes?away=notes%2Farchive%2FOld.md");
  assert.equal(hrefOf(p("lists/Films.md", "/notes/lists")), "/notes/lists?list=lists%2FFilms.md");
  assert.equal(hrefOf(p("trips/archive/Rome.md", "/plan/travel")), "/plan/travel");
  assert.deepEqual(["notes/Old.md", "notes/archive/Old.md", "people.md", "todo.md"].map((f) => inBox(p(f, ""))), [true, false, false, false]);
});
