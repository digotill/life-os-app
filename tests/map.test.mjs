// The map's reader, its measures and the words of its list (src/lib/map/pieces.ts, src/lib/life/places-logic.ts).
import test from "node:test";
import assert from "node:assert/strict";
import { far, fit, groups, offSquare, onSquare, readPiece, squares } from "../src/lib/map/pieces.ts";
import { byDay, leaveWords, long, placeless, waysOf, wayWords } from "../src/lib/life/places-logic.ts";

const num = (n) => { const o = []; do { o.push((n % 128) | (n > 127 ? 128 : 0)); n = Math.floor(n / 128); } while (n); return o; };
const part = (id, bytes) => [...num(id * 8 + 2), ...num(bytes.length), ...bytes], text = (s) => [...new TextEncoder().encode(s)], zig = (n) => num(n < 0 ? -n * 2 - 1 : n * 2);

test("a piece of the map is read: its shapes, their words, and nothing that is not drawn", () => {
  const line = [...num(9), ...zig(0), ...zig(0), ...num(10), ...zig(2048), ...zig(4096)]; // from a corner to the middle of the lower edge
  const layer = (name) => part(3, [...num(15 * 8), 2, ...part(1, text(name)), ...part(2, [...num(3 * 8), 2, ...part(2, [0, 0]), ...part(4, line)]), ...part(3, text("class")), ...part(4, part(1, text("primary"))), ...num(5 * 8), ...num(4096)]);
  const p = readPiece(Uint8Array.from([...layer("transportation"), ...layer("poi")]));
  assert.deepEqual(Object.keys(p), ["transportation"]);
  assert.deepEqual([p.transportation[0].type, p.transportation[0].tags.class, [...p.transportation[0].parts[0]]], [2, "primary", [0, 0, 0.5, 1]]);
  assert.deepEqual(readPiece(new Uint8Array()), {});
});

test("a spot goes onto the square and back, and a kilometre is a kilometre", () => {
  for (const s of [{ lat: 51.5, lon: -0.12 }, { lat: -33.9, lon: 151.2 }, { lat: 0, lon: 179 }]) { const p = onSquare(s), b = offSquare(p.x, p.y); assert.ok(Math.abs(b.lat - s.lat) < 1e-6 && Math.abs(b.lon - s.lon) < 1e-6); }
  assert.ok(Math.abs(far({ lat: 51.5, lon: 0 }, { lat: 51.6, lon: 0 }) - 11.1) < 0.1 && far({ lat: 0, lon: 179.9 }, { lat: 0, lon: -179.9 }) < 23);
});

test("all places fit in the picture, one alone is not shown from far", () => {
  const two = [{ lat: 51.5, lon: -0.1 }, { lat: 51.6, lon: -0.2 }], v = fit(two, 900, 700);
  for (const s of two) { const p = onSquare(s), k = 512 * 2 ** v.zoom; assert.ok(Math.abs(p.x - v.x) * k <= 361 && Math.abs(p.y - v.y) * k <= 261); }
  assert.equal(fit([two[0]], 900, 700).zoom, 15);
  assert.equal(fit([], 900, 700), null);
  const q = squares(0.5, 0.5, 3, 900, 700, 3);
  assert.ok(q.length >= 4 && q.every((s) => s.x >= 0 && s.x < 8 && s.y >= 0 && s.y < 8) && q[0].d <= q.at(-1).d);
  assert.ok(squares(0.01, 0.5, 3, 900, 700, 3).some((s) => s.x === 7), "the world goes on past its edge");
});

test("pins that lie on each other are one", () => {
  assert.deepEqual(groups([{ left: 0, top: 0, n: 1 }, { left: 100, top: 0, n: 2 }, { left: 10, top: 5, n: 3 }]).map((g) => g.map((p) => p.n)), [[1, 3], [2]]);
});

test("the list says when to leave, and asks for a place once for each name", () => {
  const now = new Date(2026, 4, 12, 8, 0), way = (h, m, about = false) => ({ from: "Home", mins: 75, about, leave: new Date(2026, 4, 12, h, m).toISOString() });
  assert.deepEqual([way(9, 25), way(8, 20), way(7, 59)].map((w) => leaveWords(w, now)), ["Leave at 09:25", "Leave in 20 min", "Leave now"]);
  assert.deepEqual([wayWords(way(9, 0)), wayWords({ ...way(9, 0, true), from: "", mins: 20 }), long(60)], ["1 h 15 min from Home", "about 20 min", "1 h"]);
  const s = (title, d, at = "", all_day = false) => ({ title, at, all_day, way: null, start: all_day ? `2026-05-${d}` : new Date(2026, 4, d, 10).toISOString() });
  const all = [s("Maths", 12, "Hall"), s("Lunch", 12), s("lunch", 13), s("Holiday", 13, "", true)];
  assert.deepEqual(byDay(all).map((d) => [d.day, d.stops.length]), [["2026-05-12", 2], ["2026-05-13", 2]]);
  assert.deepEqual(placeless(all), ["lunch"]);
  assert.deepEqual(placeless([...all, s("Film", 12)], ["lunch"]), ["Film"], "one that has no place for good is not asked again");
  assert.deepEqual([waysOf({ name: "A", ways: {} }, { name: "B", ways: { A: 9 } }), waysOf({ name: "A", ways: {} }, { name: "B", ways: {} })], [9, 0]);
});
