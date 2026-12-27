import test from "node:test";
import assert from "node:assert/strict";
import { keepIds, putIn } from "../src/lib/top-logic.ts";

const line = (text, done = false) => ({ text, done });

test("a removed Top 3 line goes back in its place, with its tick", () => {
  const top = [line("Post it"), line("Call Sam", true), line("Walk")];
  for (let at = 0; at < 3; at++) assert.deepEqual(putIn(top.filter((_, i) => i !== at), at, top[at]), top);
  assert.deepEqual(putIn([], 2, line("Walk")), [line("Walk")]); // the others went too
  assert.deepEqual(putIn([line("New one")], 0, { ...line("Post it"), id: 7 }), [line("Post it"), line("New one")]); // no page number in the file
});

test("a list read again keeps the ids of its lines, each once", () => {
  let id = 10;
  const next = () => ++id;
  const old = [{ ...line("A"), id: 1 }, { ...line("A"), id: 2 }, { ...line("B"), id: 3 }];
  assert.deepEqual(keepIds(old, [line("B", true), line("A"), line("A"), line("A")], next).map((t) => t.id), [3, 1, 2, 11]);
  assert.equal(old.length, 3);
});
