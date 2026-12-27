import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { calm, moves } from "../src/lib/calm.ts";

const soon = () => new Promise((r) => setTimeout(r, 5));
const clock = performance.now.bind(performance);
let later = 0; // ms that the clock of the test is ahead
performance.now = () => clock() + later;
/** A page moves, and has done so for `ms`. */
const moved = (ends, ms = 250) => { moves(ends); later += ms; };

test("an answer that comes as the move begins does not wait", async () => {
  let end;
  moved(new Promise((r) => (end = r)), 100);
  assert.equal(await Promise.race([calm(Promise.resolve(0)), soon().then(() => "late")]), 0);
  end();
  await soon();
});

test("an answer waits while a page moves, and only then", async () => {
  assert.equal(await calm(Promise.resolve(1)), 1);
  let end, got;
  moved(new Promise((r) => (end = r)));
  const answer = calm(Promise.resolve(2)).then((v) => (got = v));
  await soon();
  assert.equal(got, undefined, "it was given while the page moved");
  end();
  await answer;
  assert.equal(got, 2);
  assert.equal(await Promise.race([calm(Promise.resolve(3)), soon().then(() => "late")]), 3, "the move is over and it still waits");
});

test("an error waits too and stays the same error", async () => {
  let end;
  moved(new Promise((r) => (end = r)));
  const answer = calm(Promise.reject(new Error("no file")));
  setTimeout(end, 5);
  await assert.rejects(answer, /no file/);
});

test("a second change does not free what the first one holds too early", async () => {
  let one, two, got;
  moved(new Promise((r) => (one = r)));
  moved(new Promise((r) => (two = r)));
  one();
  await soon();
  const answer = calm(Promise.resolve(4)).then((v) => (got = v));
  await soon();
  assert.equal(got, undefined);
  two();
  await answer;
  assert.equal(got, 4);
});

test("every question of the app comes through the module that holds it", () => {
  assert.match(fs.readFileSync("vite.config.js", "utf8"), /find: \/\^@tauri-apps\\\/api\\\/core\$\/, replacement: .*src\/lib\/ipc\.ts/);
  assert.match(fs.readFileSync("src/lib/motion.ts", "utf8"), /root\.dataset\.stands = "";\s*moves\(/);
});
