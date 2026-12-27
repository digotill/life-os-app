// The letters cut from paper: the word of the year on the board, the first letters of a city on its trip.
import assert from "node:assert/strict";
import { test } from "node:test";
import { cut, initials, wrap } from "../src/lib/art/letters.ts";
import { placeIn } from "../src/lib/media/cover-logic.ts";

test("every letter and digit is cut, and stands beside the one before", () => {
  const { pieces, w } = cut("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789");
  assert.equal(pieces.length, 36);
  pieces.forEach((p, i) => { assert.ok(p.d.startsWith("M"), p.ch); if (i) assert.ok(p.x > pieces[i - 1].x + pieces[i - 1].w - 1, p.ch); });
  assert.ok(w > pieces.at(-1).x);
});

test("an accent is a piece of its own on its letter, another alphabet is written", () => {
  const a = cut("Ânimo ção");
  assert.equal(a.marked, true);
  assert.equal(a.pieces.length, 8);
  assert.deepEqual(a.pieces.map((p) => !!p.mark), [true, false, false, false, false, true, true, false]);
  assert.equal(cut("ø").pieces[0].ch, "O");
  const k = cut("京都").pieces;
  assert.deepEqual(k.map((p) => [p.ch, p.d]), [["京", ""], ["都", ""]]);
  assert.deepEqual(cut("").pieces, []);
});

test("a trip shows the first letters of its city", () => {
  for (const [name, is] of [["Lisbon", "Lis"], ["Lisbon long weekend", "Lis"], ["Trip to Kyoto", "Kyo"], ["A long weekend in Porto", "Por"], ["Weekend in the Alps", "Alp"], ["New York", "New"], ["A very long journey through the villages of Tuscany and Umbria", "Tus"], ["away", "awa"], ["La Paz", "Paz"], ["Évora", "Évo"], ["東京", "東京"], ["X", "X"], ["", ""], ["!!", ""]]) assert.equal(initials(placeIn(name) || name), is, name);
});

test("a long word of the year breaks between its words, never in one", () => {
  assert.deepEqual(wrap("Calm").rows, ["Calm"]);
  const l = wrap("Slow down and look around you");
  assert.ok(l.rows.length > 1);
  assert.equal(l.rows.join(" "), "Slow down and look around you");
  assert.equal(wrap("Internationalisation").rows.length, 1);
  assert.ok(wrap("Âme").h > wrap("Ame").h);
});
