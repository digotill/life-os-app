import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { joinLive } from "../src/lib/media/album-logic.ts";

test("the page of the photos moves in before their list is sorted and grouped", () => {
  const page = fs.readFileSync("src/routes/photos/[[view=albums]]/+page.svelte", "utf8"), scan = page.slice(page.indexOf("async function scan("), page.indexOf("async function loadAlbums("));
  const lists = [...scan.matchAll(/\bapply\(/g)].map((m) => m.index);
  assert.equal(lists.length, 2);
  let from = 0;
  for (const at of lists) { assert.match(scan.slice(from, at), /await afterSwap\(\)/); from = at; }
});
test("a live photo is still one thing, whatever its letters", () => {
  const f = (path, size = 1000) => ({ path, size });
  const all = [f("a/IMG_1.HEIC"), f("a/IMG_1.MOV"), f("a/IMG_2.JPG"), f("a/IMG_2.JPG.mp4"), f("a/IMG_3.png"), f("a/film.mov"), f("a/IMG_4.jpg"), f("a/IMG_4.avi", 2 ** 30)];
  assert.deepEqual(joinLive(all).map((c) => [c.path, c.live?.path]), [["a/IMG_1.HEIC", "a/IMG_1.MOV"], ["a/IMG_2.JPG", "a/IMG_2.JPG.mp4"], ["a/IMG_3.png", undefined], ["a/film.mov", undefined], ["a/IMG_4.jpg", undefined], ["a/IMG_4.avi", undefined]]);
});

test("a list that was joined ahead is not joined again", () => {
  const list = [{ path: "a/IMG_1.HEIC", size: 1 }, { path: "a/IMG_1.MOV", size: 1 }];
  assert.equal(joinLive(list), joinLive(list));
  assert.notEqual(joinLive([...list]), joinLive(list));
});
