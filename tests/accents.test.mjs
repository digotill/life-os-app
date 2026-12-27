import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

/** The characters a TrueType file has a glyph for (its format 4 table). */
function chars(file) {
  const b = readFileSync(new URL(`../src/lib/fonts/${file}`, import.meta.url)), out = new Set();
  for (let i = 0; i < b.readUInt16BE(4); i++) {
    const at = 12 + 16 * i;
    if (b.toString("latin1", at, at + 4) !== "cmap") continue;
    const cmap = b.readUInt32BE(at + 8), sub = cmap + b.readUInt32BE(cmap + 8), n = b.readUInt16BE(sub + 6) / 2;
    for (let k = 0; k < n; k++) for (let u = b.readUInt16BE(sub + 16 + 2 * n + 2 * k); u <= b.readUInt16BE(sub + 14 + 2 * k); u++) if (u !== 0xffff) out.add(String.fromCharCode(u));
  }
  return out;
}

test("the app's font has every Portuguese letter, light and bold", () => {
  const css = readFileSync(new URL("../src/app.css", import.meta.url), "utf8");
  for (const weight of [400, 700]) {
    const have = chars(`gaegu-accents-${weight}.ttf`);
    assert.deepEqual([..."áàâãéêíóôõúüçÁÀÂÃÉÊÍÓÔÕÚÜÇñÑ·…–—"].filter((c) => !have.has(c)), []);
    assert.match(css, new RegExp(`gaegu-accents-${weight}\\.ttf"\\) format\\("truetype"\\); font-weight: ${weight};`));
  }
});

/** The widths of the last ten glyphs of a file: the figures of one width. */
function lastTen(file) {
  const b = readFileSync(new URL(`../src/lib/fonts/${file}`, import.meta.url)), at = {};
  for (let i = 0; i < b.readUInt16BE(4); i++) at[b.toString("latin1", 12 + 16 * i, 16 + 16 * i)] = b.readUInt32BE(20 + 16 * i);
  const n = b.readUInt16BE(at.maxp + 4);
  return { tnum: !!at.GSUB && b.toString("latin1", at.GSUB, at.GSUB + 60).includes("tnum"), wide: Array.from({ length: 10 }, (_, i) => b.readUInt16BE(at.hmtx + 4 * (n - 10 + i))) };
}

test("figures have one width where the app asks for it, so a clock does not move what stands beside it", () => {
  for (const weight of [400, 700]) {
    const { tnum, wide } = lastTen(`gaegu-accents-${weight}.ttf`);
    assert.ok(tnum);
    assert.equal(new Set(wide).size, 1);
  }
  assert.equal(new Set(lastTen("serif-clock.ttf").wide).size, 1);
});
