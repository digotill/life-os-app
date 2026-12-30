import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { evenly } from "../src/lib/evenly.ts";
import { roundCut } from "../src/lib/shell/moves.ts";

test("a big move starts once three pictures in a row come at their usual pace", () => {
  assert.equal(evenly([16, 16, 16]), false, "too few to tell");
  assert.equal(evenly([3, 16, 17, 16]), true);
  assert.equal(evenly([16, 16, 180, 16, 17]), false, "one was slow just now");
  assert.equal(evenly([16, 16, 180, 16, 17, 16]), true);
  assert.equal(evenly([3, 33, 34, 33]), false, "it may still get faster");
  assert.equal(evenly([3, 80, 90, 16, 48, 52, 50]), true, "a slow window has a pace too");
});
test("a circle is told as a box with round corners, which needs no mask", () => {
  assert.equal(roundCut(100, 50, 20, 400, 300), "inset(30px 280px 230px 80px round 20px)");
  for (const f of ["src/app.css", "src/lib/shell/moves.ts"]) assert.doesNotMatch(readFileSync(new URL(`../${f}`, import.meta.url), "utf8").replace(/gradient\([^;]*|\/\*[^]*?\*\//g, ""), /clip-?path: *`?circle\(/i, f);
});
