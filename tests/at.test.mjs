import test from "node:test";
import assert from "node:assert/strict";
import { typedAt, whoFits } from "../src/lib/life/at.ts";

test("an @ starts a name only where a word starts", () => {
  assert.deepEqual(typedAt("call @Mu"), { at: 5, q: "Mu" });
  assert.deepEqual(typedAt("@"), { at: 0, q: "" });
  assert.deepEqual(typedAt("two\nlines (@sam le"), { at: 11, q: "sam le" });
  for (const no of ["me@mu", "x.com/@mu", "@@mu", "call Mum", "@Mum\n", ""]) assert.equal(typedAt(no), null, no);
  assert.equal(typedAt("me@x.com and @Jo").q, "Jo");
});

test("the names that fit, and a whole name leaves Enter alone", () => {
  const all = ["Mum", "Sam", "Sam Lee", "Júlia", "Leo Samson"], fit = (q) => whoFits(all, q).names;
  assert.deepEqual(fit(""), all);
  assert.deepEqual(fit("mu"), ["Mum"]);
  assert.deepEqual(fit("ju"), ["Júlia"]);
  assert.deepEqual(fit("sa"), ["Sam", "Sam Lee", "Leo Samson"]);
  assert.deepEqual(fit("lee"), ["Sam Lee"]);
  assert.deepEqual([whoFits(all, "Mum"), whoFits(all, "Sam ")], [{ names: [], whole: true }, { names: ["Sam Lee"], whole: true }]);
  for (const no of [" ", " mu", "Mum's", "zz"]) assert.deepEqual(fit(no), [], no);
  assert.equal(whoFits(Array.from({ length: 300 }, (_, i) => `P${i}`), "p").names.length, 8);
});
