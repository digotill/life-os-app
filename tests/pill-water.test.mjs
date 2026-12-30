// The page docs/pill.html moves by the same numbers as src-tauri/src/pill/liquid.rs and splash.rs. Both are held to
// pill-water.json, which the page wrote: WRITE=1 node --test tests/pill-water.test.mjs. The Rust test is in pill/mod.rs.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const page = fs.readFileSync(new URL("../docs/pill.html", import.meta.url), "utf8"), file = new URL("pill-water.json", import.meta.url);
const { Liquid, Shell } = new Function(`${page.match(/<script id="water">([^]*?)<\/script>/)[1]}; return { Liquid, Shell };`)();
const FRAME = 1 / 120, WIDE = 197;

/** Each play: levels with the pictures after them. */
const LEVELS = [
  [[0.5, false, 0], [0.52, false, 6]], [[0.5, false, 0], [0.52, false, 30]], [[0.44, false, 4], ...Array.from({ length: 12 }, (_, i) => [(46 + 2 * i) / 100, false, 4])],
  [[0.8, false, 0], ...Array.from({ length: 10 }, (_, i) => [(78 - 2 * i) / 100, false, 4])], [[0.5, false, 0], [0.5, true, 14]], [[0.5, true, 0], [0.5, false, 14]], [[1, false, 0], [1, false, 8]], [[0.04, false, 0], [0, false, 6]],
];
const CLOSES = [[1, 12, 0], [1, 30, 0], [-1, 40, 0], [1, 48, 0], [-1, 60, 0], [1, 24, 4], [-1, 50, 6], [1, 90, 0], [0, 20, 0], [0, 46, 0], [0, 54, 5]];

function liquid(play) {
  const l = new Liquid();
  for (const [level, muted, frames] of play) { l.go(level, muted); for (let i = 0; i < frames; i++) l.step(FRAME); }
  return [l.front, l.tail, l.dry.x, ...[0, 16, 32, 48, 64, 80, 96].map((x) => l.half(x)), ...l.outline().flat(), ...l.trace().flat()];
}
function splash([toward, out, back]) {
  const s = new Shell(); s.leave(WIDE, toward);
  for (let i = 0; i < out; i++) s.step(FRAME, WIDE);
  if (back) s.open(WIDE);
  for (let i = 0; i < back; i++) s.step(FRAME, WIDE);
  const { l, r, h, words, body } = s.shape(WIDE);
  return [l, r, h, words, body, ...s.rings().flat(), ...s.beads().flat()];
}

test("the page gives the numbers that the pill gives", () => {
  const got = { liquid: LEVELS.map((play) => ({ play, gives: liquid(play) })), splash: CLOSES.map((play) => ({ play, gives: splash(play) })) };
  if (process.env.WRITE) fs.writeFileSync(file, JSON.stringify(got, (_, v) => (typeof v === "number" ? +v.toFixed(4) : v)).replaceAll('{"play"', '\n{"play"') + "\n");
  const want = JSON.parse(fs.readFileSync(file, "utf8"));
  for (const kind of ["liquid", "splash"]) want[kind].forEach(({ gives }, i) => {
    assert.equal(got[kind][i].gives.length, gives.length, `${kind} ${i}`);
    gives.forEach((v, j) => assert.ok(Math.abs(v - got[kind][i].gives[j]) < 0.01, `${kind} ${i}, number ${j}: ${got[kind][i].gives[j]}, not ${v}`));
  });
});

test("the page needs no network", () => assert.doesNotMatch(page, /https?:|<link|\bsrc=|import\s*\(|fetch\(|@import/));
