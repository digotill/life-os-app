import { test } from "node:test";
import assert from "node:assert/strict";
import { onFirstScreen } from "../src/lib/shell/ready.ts";

test("a page's first screen: what shows with the page scrolled to its top", () => {
  const at = (top, left = 40, width = 160) => ({ top, left, right: left + width, width });
  assert.ok(onFirstScreen(at(120), 0, 1294, 860));
  assert.ok(!onFirstScreen(at(900), 0, 1294, 860), "below the fold");
  assert.ok(onFirstScreen(at(-700), 800, 1294, 860), "scrolled past, but on the first screen");
  assert.ok(!onFirstScreen(at(120, 2000), 0, 1294, 860), "off to the side in a row");
  assert.ok(!onFirstScreen(at(120, 40, 0), 0, 1294, 860), "not shown at all");
});
