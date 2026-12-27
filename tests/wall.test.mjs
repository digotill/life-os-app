// The wallpapers: what is kept, what the sliders do, and the veil that keeps small words readable (src/lib/look/wall-logic.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import * as w from "../src/lib/look/wall-logic.ts";

const flat = (v, n = 400) => ({ px: Array(n * 3).fill(v), mid: v / 255 }), PLAIN = { slope: 1, up: 0 };

test("every wallpaper has its picture in light and dark, and the lit ones their light", () => {
  for (const id of w.SMALL) for (const s of ["d", "l"]) assert.ok(existsSync(`static/wall/${id}-${s}.webp`), id + s);
  for (const x of w.WALLS.filter((x) => "lit" in x)) assert.ok(existsSync(`static/wall/${x.id}-m.webp`), x.id);
  assert.equal(w.SMALL.length, 12);
});

test("what a settings file says of the look is held in its bounds, and an old file gets the calm start", () => {
  assert.deepEqual(w.tuneOf(undefined), w.FRESH);
  assert.deepEqual(w.tuneOf({ bright: 99, contrast: -99, shine: "x" }), { bright: 20, contrast: -20, shine: 100 });
  assert.deepEqual(Object.keys(w.tunesOf({ "dry-earth": { bright: 3 }, gone: {} })), ["dry-earth"]);
  assert.deepEqual([w.edgesOf(undefined), w.clearOf(undefined), w.glassOf("mica"), w.backgroundOf("animals")], [0, 50, "frosted", "tint"]);
});

test("the veil is thin on a calm picture, thick on a harsh one, and never leaves words on a bright spot at night", () => {
  assert.ok(w.veil(flat(8), true, PLAIN) <= 0.1);
  assert.ok(w.veil(flat(250), false, PLAIN) <= 0.06);
  assert.ok(w.veil(flat(255), true, PLAIN) > w.veil(flat(110), true, PLAIN));
  assert.ok(w.veil(flat(0), false, PLAIN) > w.veil(flat(110), false, PLAIN));
});

test("contrast turns around the middle of the picture, and the filters say the same as the sums", () => {
  const calc = (css, v) => [...css.matchAll(/(brightness|contrast)\(([\d.]+)\)/g)].reduce((x, [, k, n]) => (k === "brightness" ? x * n : (x - 0.5) * n + 0.5), v);
  assert.equal(w.toneCss(w.tone(w.FRESH, 0.4)), "");
  for (const t of [{ bright: 0, contrast: 20 }, { bright: 0, contrast: -20 }, { bright: 20, contrast: -10 }, { bright: -20, contrast: 20 }]) {
    const s = w.tone({ ...t, shine: 100 }, 0.3), css = w.toneCss(s);
    for (const v of [0.2, 0.3, 0.6]) assert.ok(Math.abs(calc(css, v) - (v * s.slope + s.up)) < 0.002, css);
    if (!t.bright) assert.ok(Math.abs(0.3 * s.slope + s.up - 0.3) < 1e-9);
  }
});

test("the light of a picture is taken as it is: its two looks are two files, and app.html knows the flat names", () => {
  const html = readFileSync("src/app.html", "utf8");
  for (const x of w.WALLS.filter((x) => "flat" in x && x.id !== "plain")) assert.ok(html.includes(x.id), x.id);
});
