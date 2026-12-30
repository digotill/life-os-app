// A long list in parts. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { parts, SIZE } from "../src/lib/ui/lots.ts";

test("a list in parts loses no row and keeps the order", () => {
  const list = Array.from({ length: SIZE * 2 + 1 }, (_, i) => i), all = parts(list);
  assert.deepEqual(all.map((p) => p.length), [SIZE, SIZE, 1]);
  assert.deepEqual(all.flat(), list);
  assert.deepEqual(parts([]), []);
});
