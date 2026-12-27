import { test } from "node:test";
import assert from "node:assert/strict";
import postcss from "postcss";
import gate from "../scripts/hover-gate.mjs";

const run = (css) => postcss([gate]).process(css, { from: undefined }).css.replace(/\s+/g, " ").replace(/\{ ?/g, "{ ");

test("a hover rule moves behind the mouse query, the rest of its selectors stay", () => {
  assert.equal(run(".row:hover .x, .x:focus-visible { opacity: 1 }"), ".x:focus-visible { opacity: 1 }@media (hover: hover) and (pointer: fine) { .row:hover .x { opacity: 1 } }");
  assert.equal(run(".a:hover { color: red }"), "@media (hover: hover) and (pointer: fine) { .a:hover { color: red } }");
});

test("a rule already behind it, and :not(:hover), are left alone", () => {
  const done = "@media (hover: hover) and (pointer: fine) { .a:hover { color: red } }";
  assert.equal(run(done), done);
  assert.equal(run(".a:not(:hover) { opacity: 0 }"), ".a:not(:hover) { opacity: 0 }");
});
