// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mixed } from "../src/lib/settle.ts";

const sorted = (w) => [...w].sort().join("");

test("letters move only inside their own word, so each word keeps its width", () => {
  const text = "Write today's journal, 3 of 12 (£1,200) · 14:30";
  const out = mixed(text, 0, () => 0);
  assert.notEqual(out, text);
  assert.equal(out.length, text.length);
  assert.deepEqual(out.split(" ").map(sorted), text.split(" ").map(sorted));
  assert.ok(out.includes("3 ") && out.includes("12 (£1,200) · 14:30"), out); // numbers are never wrong
});

test("the text comes right from left to right", () => {
  const text = "Finish setting up";
  assert.equal(mixed(text, 1, () => 0), text);
  assert.ok(mixed(text, 0.5, () => 0).startsWith("Finish s"));
});
