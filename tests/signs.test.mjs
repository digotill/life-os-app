import assert from "node:assert/strict";
import test from "node:test";
import { FALL, GAP, CLOSE, RISE, fallen, own, samePlace, shift, shows, signOf, starts } from "../src/lib/media/signs-logic.ts";

test("a picture is gone in 380 ms and back in 300, and the gap is closed with it", () => {
  assert.deepEqual([FALL, RISE, GAP, CLOSE], [380, 300, 120, 240]);
  assert.ok(GAP + CLOSE <= FALL);
});

test("the signs are as small as in the wallpapers, and never too many move", () => {
  assert.deepEqual(signOf(232, 174), { w: 8, h: 11, k: 1 });
  for (const [w, h, n] of [[232, 174, 1], [232, 174, 6], [356, 200, 6], [1100, 800, 1], [390, 600, 1], [60, 90, 1]]) {
    const s = signOf(w, h, n), pieces = Math.round(w / s.w / s.k) * Math.round(h / s.h / s.k) * n;
    assert.ok(pieces <= 900, `${pieces} pieces for ${n} of ${w} x ${h}`);
    assert.ok(s.w >= 8 && s.w < 20, `a sign of ${s.w} px`);
  }
});

test("each sign goes in its time: the lower ones first, all of them gone at the end", () => {
  const cols = 24, rows = 16, s = starts(cols, rows, () => 0.5);
  assert.equal(s.length, cols * rows);
  assert.ok(s[0] > s[s.length - 1], "the top goes last");
  for (const x of s) { assert.ok(own(0, x) <= 0, "at first it is part of the picture"); assert.ok(own(1, x) >= 1 - 1e-6, "at the end it is gone"); }
  assert.deepEqual([fallen(0), fallen(1), shows(0), shows(1)], [0, 1, 1, 0]);
  assert.ok(fallen(0.5) < 0.5, "slow first");
});

test("what stays goes from its old place to the new one, and stands still when it did not move", () => {
  const a = { left: 10, top: 20, width: 100, height: 50 };
  assert.equal(shift(a, { ...a, left: 10.3 }), undefined);
  assert.equal(shift(a, { left: 30, top: 80, width: 50, height: 25 }), "translate(-20.00px, -60.00px) scale(2.0000, 2.0000)");
});

test("a file that was put back is found by its folder and name", () => {
  const whole = "C:\\Users\\me\\OneDrive\\02_Files\\Pictures\\Photos\\2024\\2024-03\\IMG_1.jpg";
  assert.ok(samePlace(whole, "OneDrive/02_Files/Pictures/Photos/2024/2024-03/img_1.jpg"));
  assert.ok(samePlace(whole, whole));
  assert.ok(!samePlace(whole, "OneDrive/02_Files/Pictures/Photos/2024/2024-04/IMG_1.jpg"));
  assert.ok(!samePlace("C:\\a\\BIMG_1.jpg", "IMG_1.jpg"), "only whole names count");
});
