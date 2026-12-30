// Run: node --test tests/said-logic.test.mjs. What the page of a title says of it.
import { test } from "node:test";
import assert from "node:assert/strict";
import { ctaOf, factsOf, rowName, rowSaid, rowsIn, saidOf, seasonsOf } from "../src/lib/media/said-logic.ts";

const files = (n, kind = "mp4", size = 1e9) => Array.from({ length: n }, (_, i) => ({ rel: `${i + 1}`, sub: "", size, kind }));
const prog = (o) => Object.fromEntries(Object.entries(o).map(([rel, [pos, done = false]]) => [rel, { rel, pos, done }]));
const long = () => 3000, none = () => 0;

test("a film says what is left, where he stopped, or how long it is", () => {
  const film = { kind: "movie", items: files(1) };
  assert.deepEqual(saidOf(film, 0, true, prog({ 1: [1500] }), long), { note: "25 min left", ratio: 0.5 });
  assert.deepEqual(saidOf(film, 0, true, prog({ 1: [1500] }), none), { note: "Stopped at 25:00", ratio: -1 });
  assert.equal(saidOf(film, 0, false, {}, long).note, "50 min");
  assert.equal(saidOf(film, 0, false, {}, none).note, "1.0 GB");
  assert.equal(saidOf(film, 0, true, prog({ 1: [0, true] }), long).note, "Watched · 50 min");
  assert.equal(saidOf({ kind: "movie", items: [] }, 0, false, {}, long).note, "");
});
test("a series says the episode, a manga the chapter and the page", () => {
  const show = { kind: "series", items: files(16) }, book = { kind: "manga", items: files(4, "cbz") };
  assert.deepEqual(saidOf(show, 3, true, prog({ 1: [0, true], 4: [1740] }), long), { note: "Episode 4 of 16 · 21 min left", ratio: 1 / 16 });
  assert.equal(saidOf(show, 1, true, prog({ 1: [0, true] }), long).note, "Episode 2 of 16");
  assert.deepEqual(saidOf(show, 0, false, {}, long), { note: "16 episodes", ratio: -1 });
  assert.equal(saidOf(book, 1, true, prog({ 1: [20, true], 2: [9] }), long).note, "Chapter 2 of 4 · page 9");
  assert.equal(saidOf({ kind: "comic", items: files(1) }, 0, false, {}, long).note, "1 chapter");
  assert.equal(saidOf(book, 0, true, prog({ 1: [9, true], 2: [9, true], 3: [9, true], 4: [9, true] }), long).note, "4 chapters · all read");
});
test("the button starts, goes on, or begins again", () => {
  const show = { kind: "series", items: files(2) }, book = { kind: "manga", items: files(1) };
  assert.equal(ctaOf(show, prog({ 1: [2] })), "Start");
  assert.equal(ctaOf(show, prog({ 1: [0, true] })), "Continue");
  assert.equal(ctaOf(show, prog({ 1: [0, true], 2: [0, true] })), "Watch again");
  assert.equal(ctaOf(book, prog({ 1: [1] })), "Start");
  assert.equal(ctaOf(book, prog({ 1: [5, true] })), "Read again");
});
test("a row has its number once, and only what is known", () => {
  assert.equal(rowName("The invitation", 1), "1. The invitation");
  for (const own of ["Episode 4", "E4", "S01E04 The letter", "04 - The letter", "Chapter 10", "Ep. 4"]) assert.equal(rowName(own, 4), own);
  assert.equal(rowName("Escape", 2), "2. Escape");
  assert.deepEqual(rowSaid("series", { rel: "1", pos: 1740, done: false }, 3000), { note: "50 min · 21 min left", ratio: 0.58 });
  assert.equal(rowSaid("series", undefined, 0).note, "");
  assert.equal(rowSaid("series", { rel: "1", pos: 65, done: false }).note, "Stopped at 1:05");
  assert.equal(rowSaid("manga", { rel: "1", pos: 9, done: false }).note, "Page 9");
  assert.equal(rowSaid("manga", { rel: "1", pos: 9, done: true }).note, "Read");
});
test("a fact that is not known is left out", () => {
  const said = (t, p, l) => Object.fromEntries(factsOf(t, p, l).filter(([, v]) => v));
  assert.deepEqual(said({ kind: "series", items: files(2) }, prog({ 1: [0, true] }), (rel) => (rel === "1" ? 3000 : 0)), { Seen: "1 of 2", Size: "2.0 GB", Format: "MP4" });
  assert.deepEqual(said({ kind: "movie", items: files(1) }, {}, long), { Length: "50 min", Size: "1.0 GB", Format: "MP4" });
  assert.deepEqual(said({ kind: "manga", items: [...files(1, "cbz"), ...files(1, "dir", 0)] }, {}, long), { Read: "0 of 2", Format: "CBZ, Folder of pictures" });
});
test("seasons are a choice from two on, and a long list builds what is in view", () => {
  assert.deepEqual(seasonsOf([{ sub: "Season 1" }, { sub: "Season 1" }]), []);
  assert.deepEqual(seasonsOf([{ sub: "Season 1" }, { sub: "Season 2" }]), ["Season 1", "Season 2"]);
  assert.deepEqual(rowsIn(100, 0, 900, 50), [0, 100]);
  assert.deepEqual(rowsIn(1000, -500, 900, 50), [0, 14]);
  assert.deepEqual(rowsIn(1000, 20000, 900, 50), [394, 424]);
  assert.deepEqual(rowsIn(1000, 90000, 900, 50), [999, 1000]);
  assert.deepEqual(rowsIn(25, 0, 200, 50, 4), [0, 25]); // 100 in rows of four: all of them
  assert.deepEqual(rowsIn(250, 5000, 200, 50, 4), [94, 110]);
});
