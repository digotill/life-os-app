// The line in Photos about new photos on their way in. Run: node --test tests/review-logic.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { brokenSays, cloudSays, goingSays, movingSays, phoneSays, rollSays, strangersSay, waitSays, zipsSays } from "../src/lib/media/review-logic.ts";

const s = { roll: 0, cloud: 0, roll_new: false, zips: 20, bytes: 0, spent: 0, freed: 0, waiting: 0, have: 0, twice: 0, bad: 0, moving: false, moved: 0, to_move: 0, came: false, stayed: "", broken: [], others: 0, kinds: [], going: false, zip: 0, of: 0, done: 0, all: 0, why: "" };

test("the line says it in words", () => {
  assert.deepEqual([rollSays({ ...s, roll: 1 }), rollSays({ ...s, roll: 478 })], ["1 photo or film from your phone is in the folder Camera Roll.", "478 photos and films from your phone are in the folder Camera Roll."]);
  assert.deepEqual([phoneSays(true, 5), phoneSays(false, 1).split(".")[0], phoneSays(false, 0).startsWith("Turn this on")], ["New ones in Camera Roll come in by themselves.", "1 waits in Camera Roll", true]);
  assert.deepEqual([cloudSays(s), cloudSays({ ...s, roll: 3, cloud: 1 })], ["", "1 of them is only online and is downloaded first."]);
  assert.deepEqual([zipsSays(s), zipsSays({ ...s, zips: 1 })], ["20 files from Google are here.", "1 file from Google is here."]);
  assert.deepEqual([goingSays(s), goingSays({ ...s, zip: 3, of: 62 }), goingSays({ ...s, zip: 3, of: 62, done: 1204, all: 30000 })], ["Looking at the files", "Looking through file 3 of 62", "File 3 of 62. 1,204 of 30,000 photos and films looked at."]);
  assert.deepEqual([waitSays(1), waitSays(40000)], ["1 photo or film waits on this computer and is not in Photos yet.", "40,000 photos and films wait on this computer and are not in Photos yet."]);
  assert.deepEqual([movingSays(s), movingSays({ ...s, moved: 1200, to_move: 40000 })], ["Looking at what is there.", "Moving photos: 1,200 of 40,000."]);
  assert.equal(brokenSays(["takeout-1.zip"]), "takeout-1.zip is broken. Download it from Google again.");
  assert.equal(brokenSays(["a.zip", "b.zip"]), "2 files are broken. Download them from Google again: a.zip, b.zip.");
});

test("it says why the photos with nobody he knows are not all there", () => {
  const f = { on: true, looked: 0, named: 3, keys: [] };
  assert.match(strangersSay({ ...f, on: false }, 100), /No faces were looked for yet/);
  assert.match(strangersSay({ ...f, looked: 100, named: 0 }, 100), /Nobody has a name yet/);
  assert.equal(strangersSay({ ...f, looked: 40000 }, 50000), "40,000 of 50,000 photos were looked at so far.");
  assert.equal(strangersSay({ ...f, looked: 49900 }, 50000), "", "films have no faces");
});
