// What Media > Home shows first. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { begunNow, inTurn } from "../src/lib/media/home-logic.ts";

const file = (rel, more = {}) => ({ rel, kind: "mp4", ...more });
const show = { name: "Show", kind: "series", items: [file("s1"), file("s2")] }, film = { name: "Film", kind: "movie", items: [file("f")] }, book = { name: "Book", kind: "manga", items: [file("b1", { kind: "cbz" })] };

test("only what is begun and not finished, the last one opened first", () => {
  const map = (l) => Object.fromEntries(l.map(([rel, pos, done = false]) => [rel, { rel, pos, done }]));
  assert.deepEqual(begunNow([show, film, book], map([["f", 90], ["s1", 0, true], ["b1", 1]])).map((x) => [x.title.name, x.at]), [["Show", 1], ["Film", 0]]);
  assert.deepEqual(begunNow([show, film], map([["f", 0, true], ["s1", 0, true], ["s2", 0, true]])), []);
  assert.deepEqual(begunNow([film], map([["f", 90]]), () => true), []);
  assert.deepEqual(begunNow([{ ...film, items: [file("f", { bad: "HEVC" })] }], map([["f", 90]])), []);
});

test("games and titles take turns, a game first when it was played today or yesterday", () => {
  const now = new Date(2026, 0, 1, 9), g = (id, last) => ({ id, last });
  assert.deepEqual(inTurn(["a", "b", "c", "d"], [g(1, "2025-12-31")], now).map((x) => x.id ?? x), [1, "a", "b", "c", "d"]);
  assert.deepEqual(inTurn(["a", "b"], [g(1, "2025-12-30"), g(2, "2025-12-01")], now).map((x) => x.id ?? x), ["a", 1, "b", 2]);
  assert.deepEqual(inTurn([], [], now), []);
});
