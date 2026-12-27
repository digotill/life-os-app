import test from "node:test";
import assert from "node:assert/strict";
import { sameOr } from "../src/lib/remember.ts";

test("sameOr: a list read again that says the same stays the one the page has", () => {
  const old = [{ title: "Dune", rating: 4 }], again = [{ title: "Dune", rating: 4 }], other = [{ title: "Dune", rating: 5 }];
  assert.equal(sameOr(old, again), old);
  assert.equal(sameOr(old, other), other);
  assert.equal(sameOr(undefined, again), again);
  const seen = new Set(["dune"]), more = new Set(["dune", "heat"]);
  assert.equal(sameOr(seen, new Set(["dune"])), seen);
  assert.equal(sameOr(seen, more), more);
});
