import { test } from "node:test";
import assert from "node:assert/strict";
import { made, silence } from "../src/lib/noise.ts";

test("rain and static are quiet, equally loud, and go round without a seam", () => {
  let s = 7; const random = () => (s = (s * 16807) % 2147483647) / 2147483647;
  for (const kind of ["rain", "static"]) {
    const all = made(kind, 24000, 3, random), rms = Math.sqrt(all.reduce((x, v) => x + v * v, 0) / all.length);
    assert.equal(all.length, 72000);
    assert.ok(Math.abs(rms - 0.09) < 0.002, `${kind}: ${rms}`);
    assert.ok(Math.abs(all.reduce((x, v) => x + v, 0) / all.length) < 0.002, "it swings around the middle");
    const step = all.slice(1).reduce((m, v, i) => Math.max(m, Math.abs(v - all[i])), 0);
    assert.ok(Math.abs(all[0] - all.at(-1)) <= step, `${kind}: a jump at the seam`);
    const loud = (from, to) => Math.sqrt(all.slice(from, to).reduce((x, v) => x + v * v, 0) / (to - from));
    assert.ok(loud(0, 6000) / loud(30000, 36000) > 0.6 && loud(0, 6000) / loud(30000, 36000) < 1.7, `${kind}: no hole where the end runs into the start`);
  }
});

test("the silence that goes along is a WAV file of the length it says", () => {
  const b = silence(10), v = new DataView(b.buffer);
  assert.equal(String.fromCharCode(...b.slice(0, 4), ...b.slice(8, 12)), "RIFFWAVE");
  assert.deepEqual([v.getUint32(4, true) + 8, v.getUint32(40, true), v.getUint32(24, true)], [b.length, 80_000, 8000]);
  assert.ok(b.slice(44).every((x) => x === 128));
});
