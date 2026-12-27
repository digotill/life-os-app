// The one fold: how far it is, what it uncovers, and that no part has a second way to fold.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { go, missing, stands, uncovered } from "../src/lib/ui/fold-logic.ts";

const FRAME = 1 / 60;
/** All places on the way, one for each picture. */
function way(from, to, far = Math.abs(to - from.e)) {
  const out = [from];
  while (!stands(out.at(-1), to) && out.length < 200) out.push(go(out.at(-1), to, far, FRAME));
  return out;
}

test("it goes all the way without a jump, never past its place, and ends", () => {
  for (const far of [60, 360, 1000]) for (const [a, b] of [[0, far], [far, 0]]) {
    const l = way({ e: a, v: 0 }, b);
    assert.ok(l.length < 45, `${far} px takes ${l.length} pictures`);
    for (let i = 1; i < l.length; i++) {
      assert.ok(Math.abs(l[i].e - l[i - 1].e) < far * 0.16, "a jump");
      assert.ok((l[i].e - l[i - 1].e) * (b - a) >= 0 && l[i].e >= -0.001 && l[i].e <= far + 0.001, "it goes back, or too far");
    }
  }
});

test("a press halfway turns it round from where it is, with the speed it has", () => {
  for (const share of [0.3, 0.7]) {
    const at = way({ e: 0, v: 0 }, 400).find((x) => x.e > 400 * share), back = way(at, 0, 400);
    assert.ok(back[1].e > at.e - 5, "it does not snap back");
    for (let i = 1; i < back.length; i++) assert.ok(Math.abs(back[i].e - back[i - 1].e) < 64);
    assert.ok(Math.min(...back.map((x) => x.e)) > -20);
  }
});

test("two late pictures are one longer step to the same place", () => {
  const one = go({ e: 0, v: 0 }, 300, 300, 2 * FRAME), two = go(go({ e: 0, v: 0 }, 300, 300, FRAME), 300, 300, FRAME);
  assert.ok(Math.abs(one.e - two.e) < 1e-9 && Math.abs(one.v - two.v) < 1e-9);
});

test("what stands below starts in its old place and ends in its new one", () => {
  assert.equal(missing(300, 300, 0), 300);
  assert.equal(missing(300, 300, 300), 0);
  assert.equal(missing(1762, 900, 0), 1762, "a card of three windows");
  assert.equal(missing(1762, 900, 900), 862, "the rest of it is out of sight");
  assert.equal(missing(40, 900, 900), 0, "a neighbour in a row, that goes less far");
  assert.equal(missing(0, 0, 0), 0);
});

test("the lines are uncovered from the top", () => {
  assert.deepEqual([0, 50, 90, 130].map((edge) => uncovered(40, 50, edge)), [0, 10, 50, 50]);
});

test("no fold has a move of its own", () => {
  for (const f of ["src/lib/settings/Fold.svelte", "src/lib/settings/Part.svelte", "src/lib/wellbeing/Fold.svelte", "src/lib/pc/Group.svelte", "src/lib/ui/Unfold.svelte"]) assert.doesNotMatch(fs.readFileSync(f, "utf8"), /@keyframes|\.animate\(|transition:\w+[={ >]/, f);
});
