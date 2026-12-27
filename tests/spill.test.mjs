// Run: npm test. A box of clips opens.
import { test } from "node:test";
import assert from "node:assert/strict";
import { flight } from "../src/lib/media/spill.ts";

const box = { left: 600, top: 300, width: 200, height: 112 }, own = { left: 40, top: 500, width: 300, height: 168 };
test("a clip starts in its box and ends in its own place, exactly", () => {
  for (let i = 0; i < 6; i++) {
    assert.match(flight(box, own, i, 0).transform, /^translate\(510\.00px, -2\d\d\.00px\) rotate\(-?\d\.00deg\) scale\(0\.5467\)$/);
    assert.equal(flight(box, own, i, 0).opacity, 0);
    assert.deepEqual(flight(box, own, i, 1), { transform: "translate(0.00px, 0.00px) rotate(0.00deg) scale(1.0000)", opacity: 1 });
  }
});
test("the first one leaves first, and none turns back on its way", () => {
  const x = (i, k) => +/translate\((-?[\d.]+)/.exec(flight(box, own, i, k).transform)[1];
  assert.ok(x(0, 0.3) < x(1, 0.3) && x(1, 0.3) < x(5, 0.3));
  for (let i = 0; i < 6; i++) for (let k = 0.05; k <= 1; k += 0.05) assert.ok(x(i, k) <= x(i, k - 0.05));
});
