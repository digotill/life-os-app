// Run: npm test. The motion of a folder that opens into its clips, and its way back.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spring, frames, between, corners, part, scrollFor, fit, mixPose, drawn, speedOn, mixBox, through } from "../src/lib/media/unfold.ts";

const near = (a, b, by = 0.003) => assert.ok(Math.abs(a - b) <= by, `${a} is not ${b}`);
test("it opens and folds in time, and never goes past the end", () => {
  for (const [from, to] of [[0, 1], [1, 0]]) {
    const s = spring(from, 0, to);
    near(s.at(0).x, from);
    near(s.at(s.ms).x, to);
    assert.ok(s.ms >= 200 && s.ms <= 450, `${s.ms}`);
    let was = from;
    for (let t = 0; t <= s.ms; t += 8) { const { x } = s.at(t); assert.ok(to ? x >= was && x <= 1 : x <= was && x >= 0); was = x; }
  }
  assert.ok(spring(1, 0, 0).ms < spring(0, 0, 1).ms); // the way back is shorter
});
test("it moves in the first frame", () => assert.ok(spring(0, 0, 1).at(16).x > 0.04));
test("turned round halfway it goes on from where it is, with its speed", () => {
  const out = spring(0, 0, 1);
  for (const at of [16, 60, 120, 200]) {
    const { x, v } = out.at(at), back = spring(x, v, 0);
    near(back.at(0).x, x, 1e-9);
    near(back.at(0).v, v, 1e-9);
    assert.ok(back.at(8).x > x - 0.03); // no jump
    near(back.at(back.ms).x, 0);
    for (let t = 0; t <= back.ms; t += 8) assert.ok(back.at(t).x <= 1.0001);
  }
});
test("the frames end exactly on the end", () => {
  const f = frames(spring(0.4, 0.001, 1), (x) => ({ opacity: x }));
  near(f[0].opacity, 0.4, 1e-9);
  assert.equal(f.at(-1).opacity, 1);
  assert.equal(frames(spring(1, 0, 1), (x) => ({ opacity: x })).at(-1).opacity, 1); // already there
});
test("a picture lies over the folder at the start and in its own place at the end", () => {
  const folder = { left: 300, top: 400, width: 200, height: 100 }, head = { left: 20, top: 50, width: 400, height: 200 };
  assert.equal(between(folder, head, 0), "translate(280.00px, 350.00px) scale(0.5000, 0.5000)");
  assert.equal(between(folder, head, 1), "translate(0.00px, 0.00px) scale(1.0000, 1.0000)");
});
test("one part comes after another", () => {
  assert.deepEqual([0, 0.2, 0.5, 0.8, 1].map((x) => part(x, 0.2, 0.8)).map((x) => +x.toFixed(2)), [0, 0, 0.5, 1, 1]);
});
test("Back finds the same place, and a folder that is out of sight is brought in", () => {
  const box = (top) => ({ left: 0, top, width: 200, height: 100 });
  assert.equal(scrollFor(box(300), 640, 60, 800), 640); // in view: not a pixel
  assert.equal(scrollFor(box(1000), 640, 60, 800), 640 + 1000 - 380); // below
  assert.equal(scrollFor(box(-900), 640, 60, 800), 0); // above, and never under 0
});

test("the corners look as round in the folder as they do there, however far the picture is stretched", () => {
  const small = { left: 0, top: 0, width: 100, height: 50 }, big = { left: 9, top: 9, width: 400, height: 100 };
  assert.equal(corners(small, big, 11, 13, 1), "inset(0px round 13.00px / 13.00px)");
  assert.equal(corners(small, big, 11, 13, 0), "inset(0px round 44.00px / 22.00px)"); // 44 px at a quarter of the width are 11 px
});

const box = (left, top, width, height) => ({ left, top, width, height });
test("a picture stands whole in its room, or fills it", () => {
  assert.deepEqual(fit(box(0, 0, 200, 100), 1), box(50, 0, 100, 100));
  assert.deepEqual(fit(box(0, 0, 200, 100), 1, true), box(0, -50, 200, 200));
  assert.deepEqual(fit(box(10, 10, 100, 200), 2), box(10, 85, 100, 50));
  assert.deepEqual(fit(box(10, 10, 100, 200), 2, true), box(-140, 10, 400, 200));
});
/** Where the corners of a part lie once it is drawn, from its transform and its clip. */
function seen({ transform, clipPath }, own) {
  const [x, y] = transform.match(/translate\(([-\d.]+)px, ([-\d.]+)px/).slice(1).map(Number), s = +transform.match(/scale\(([\d.]+)/)[1];
  const [t, r, b, l] = clipPath.match(/-?[\d.]+(?=px)/g).map(Number), left = own.left + own.width / 2 + x - (own.width / 2) * s, top = own.top + own.height / 2 + y - (own.height / 2) * s;
  return box(left + l * s, top + t * s, (own.width - l - r) * s, (own.height - t - b) * s);
}
const same = (a, b, by = 0.6) => { for (const k of ["left", "top", "width", "height"]) near(a[k], b[k], by); };
test("a picture starts exactly on its tile and ends exactly at rest, also when the tile cuts it", () => {
  const own = box(300, 80, 900, 600), tile = box(20, 400, 200, 200);
  const from = { box: fit(tile, 1.5, true), cut: tile, r: 14, turn: 0 }, to = { box: own, cut: own, r: 14, turn: 0 };
  same(seen(drawn(mixPose(from, to, 0), own), own), tile);
  const end = drawn(mixPose(from, to, 1), own);
  assert.match(end.transform, /translate\(0\.00px, 0\.00px\) rotate\(0\.000deg\) scale\(1\.00000\)/);
  assert.match(end.clipPath, /^inset\(-?0\.00px -?0\.00px -?0\.00px -?0\.00px round 14\.00px\)$/);
  same(seen(drawn(mixPose(from, to, 0.5), own), own), box(160, 240, 550, 400));
  assert.match(drawn(from, own).clipPath, new RegExp(`round ${(14 / (300 / 900)).toFixed(2)}px`)); // as round as the tile, though it is drawn smaller
});
test("a film stands in a wider box than its picture: the picture lies on the tile", () => {
  const own = box(100, 100, 1000, 500), pic = fit(own, 1.6), tile = box(50, 700, 160, 100);
  same(seen(drawn({ box: tile, cut: tile, r: 0, turn: 0 }, own, pic), own), tile);
});
test("turned round, a flight goes on with the speed it has, also to another place", () => {
  const a = box(0, 0, 100, 100), b = box(400, 0, 500, 500), half = box(200, 0, 300, 300);
  near(speedOn(a, b, 0.004, half, a), -0.008, 1e-9); // half the way is left, so twice as many ways a ms, and away from it
  near(speedOn(a, b, 0.004, half, b), 0.008, 1e-9);
  assert.equal(speedOn(a, b, 0.004, half, half), 0);
  const s = spring(0, -0.008, 1); // it still goes on a little, then comes
  assert.ok(s.at(8).x < 0 && s.at(8).x > -0.1);
  near(s.at(s.ms).x, 1);
});

test("a card that turns halfway goes on from where it is and lands on its new end", () => {
  const at = { left: 40, top: 60, width: 300, height: 200 }, end = { left: 400, top: 100, width: 120, height: 90 };
  for (const x of [0, 0.3, 0.8]) {
    const from = through(at, end, x), now = mixBox(from, end, x), last = mixBox(from, end, 1);
    for (const k of ["left", "top", "width", "height"]) { near(now[k], at[k], 0.01); near(last[k], end[k], 0.01); }
  }
});
