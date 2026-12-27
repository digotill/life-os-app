// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { pickGroups, monthName } from "../src/lib/media/pick-logic.ts";

test("the picker lists still pictures by month, searched by month or year, never private ones", () => {
  const c = (game, path) => ({ game, path });
  const list = [c("2024-03", "P/2024/a.jpg"), c("2024-03", "P/2024/b.MP4"), c("2023-12", "P/2023/c.HEIC"), c("2023-12", "P\\_private\\d.jpg")];
  assert.deepEqual(pickGroups(list, "").map((g) => [g.key, g.items.length]), [["2024-03", 1], ["2023-12", 1]]);
  assert.deepEqual(pickGroups(list, "march 2024").map((g) => g.key), ["2024-03"]);
  assert.deepEqual(pickGroups(list, "2023").map((g) => g.key), ["2023-12"]);
  assert.deepEqual(pickGroups(list, "dec").map((g) => g.key), ["2023-12"]);
  assert.equal(pickGroups(list, "2019").length, 0);
  assert.equal(monthName("2024-03"), "March 2024");
  assert.equal(monthName("blurry"), "blurry");
});
