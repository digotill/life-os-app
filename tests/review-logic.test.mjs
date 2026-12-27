// The review of new photos: months, piles, the ways to pick, and the lines. Run: node --test tests/review-logic.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { betterSays, canReplace, doubtSays, parts, brokenSays, countOf, goingSays, groupsOf, isFilm, mayHaveSays, momentSays, monthSays, nextAfter, restSays, sizeSays, takesSays, waitSays, whatSays, wholeDays, rollSays, cloudSays, zipsSays } from "../src/lib/media/review-logic.ts";

const at = (s) => new Date(s).getTime() / 1000;
const one = (rel, when, more = {}) => ({ rel, film: "", at: at(when), size: 1000, mtime: 0, key: rel, thumb: false, w: 0, h: 0, dated: true, shot: false, pile: 0, twin: null, ...more });
const all = [
  one("2024/2024-08/a.jpg", "2024-08-17T18:00:00"), one("2024/2024-08/b1.jpg", "2024-08-17T16:00:05", { pile: 1 }), one("2024/2024-08/b2.jpg", "2024-08-17T16:00:01", { pile: 1 }),
  one("2024/2024-08/c.mp4", "2024-08-16T11:00:00"), one("2024/2024-08/d.png", "2024-08-16T10:00:00", { shot: true }),
  one("2024/2024-07/e.jpg", "2024-07-01T10:00:00", { twin: { rel: "x", sure: true, larger: true } }), one("2024/2024-07/f.jpg", "2024-07-01T09:00:00", { twin: { rel: "x", sure: false, larger: false }, pile: 2 }),
  one("No date/g.jpg", "2025-12-31T09:00:00", { dated: false }),
];
const says = (f) => groupsOf(all, f, 10).map((g) => `${g.key}: ${g.items.map((t) => t.items.map((i) => i.rel.split("/").at(-1)[0] + (i.rel.match(/\d(?=\.)/)?.[0] ?? "")).join("+")).join(" ")}`);

test("the wall goes by month, a pile is one tile, and a sure double is not on it", () => {
  assert.deepEqual(says("all"), ["2024-08: a b1+b2 c d", "2024-07: f", ": g"]);
  assert.deepEqual(says("photos"), ["2024-08: a b1+b2", "2024-07: f", ": g"]);
  assert.deepEqual([says("films"), says("shots")], [["2024-08: c"], ["2024-08: d"]]);
  // Side by side, and one that is left alone of its pile is no pile.
  assert.deepEqual(says("alike"), ["pile 1: b1 b2"]);
  assert.deepEqual(["all", "photos", "films", "shots", "alike"].map((f) => countOf(all, f)), [7, 5, 1, 1, 2]);
});

test("the whole day takes all of the days that have a picked one", () => {
  const day = (...l) => wholeDays(all, (r) => l.includes(r)).map((r) => r.split("/").at(-1));
  assert.deepEqual(day("2024/2024-08/a.jpg"), ["a.jpg", "b1.jpg", "b2.jpg"]);
  assert.deepEqual(day("No date/g.jpg"), ["g.jpg"]);
  assert.deepEqual(day("2024/2024-08/c.mp4", "2024/2024-07/f.jpg"), ["c.mp4", "d.png", "e.jpg", "f.jpg"]);
});

test("after one leaves the large view the next one comes, at the end the one before", () => {
  const go = (n, ...gone) => nextAfter(all, n, new Set(gone.map((k) => all[k].rel))).split("/").at(-1);
  assert.deepEqual([go(0, 0), go(1, 1, 2), go(7, 7), go(7, 7, 6)], ["b1.jpg", "c.mp4", "f.jpg", "e.jpg"]);
  assert.equal(nextAfter([all[0]], 0, new Set([all[0].rel])), "");
});

test("the lines say it in words", () => {
  const s = { roll: 0, cloud: 0, roll_new: false, zips: 62, bytes: 0, spent: 0, freed: 0, waiting: 0, larger: 0, marks: 0, have: 0, twice: 0, bad: 0, broken: [], others: 0, kinds: [], going: false, zip: 0, of: 0, done: 0, all: 0, why: "" };
  assert.deepEqual([rollSays({ ...s, roll: 1 }), rollSays({ ...s, roll: 478 })], ["1 photo or film lies in the old Camera Roll.", "478 photos and films lie in the old Camera Roll."]);
  assert.deepEqual([cloudSays(s), cloudSays({ ...s, roll: 3, cloud: 1 }).split(".")[0], cloudSays({ ...s, cloud: 12 }).split(".")[0]], ["", "1 more is only in the cloud", "12 of the old Camera Roll are only in the cloud"]);
  assert.equal(restSays({ ...s, cloud: 12 }).length + restSays({ ...s, roll: 3, cloud: 12 }).length, 1);
  assert.deepEqual([zipsSays(s), zipsSays({ ...s, zips: 1 })], ["62 files from Google are here.", "1 file from Google is here."]);
  assert.deepEqual([goingSays(s), goingSays({ ...s, zip: 3, of: 62 }), goingSays({ ...s, zip: 3, of: 62, done: 1204, all: 30000 })], ["Looking at the files", "Looking through file 3 of 62", "File 3 of 62. 1,204 of 30,000 photos and films looked at."]);
  assert.deepEqual([waitSays(0), waitSays(1204), mayHaveSays(0), mayHaveSays(2)], ["New photos", "1,204 to look at", "", "2 you may have already"]);
  assert.deepEqual([whatSays(all), whatSays([all[3]]), whatSays([])], ["7 photos, 1 film", "1 film", "0 photos"]);
  assert.deepEqual(restSays({ ...s, zips: 0, spent: 62, freed: 125e9, bad: 1, others: 2, kinds: ["avi"] }), ["1 photo or film could not be read.", "2 files of a kind that Photos cannot show stayed in the zips (avi).", "All is read. What did not come is only in the 62 zip files in Downloads, 125.0 GB."], "they do not go while something is only in there");
  assert.deepEqual(restSays({ ...s, zips: 0, spent: 62, freed: 125e9 }), ["All is read. The 62 zip files in Downloads can go now, 125.0 GB."]);
  assert.match(restSays({ ...s, others: 9, kinds: [..."abcdefgh"] })[0], /\(a, b, c, d, e, f and more\)/);
  assert.deepEqual([restSays({ ...s, zips: 3, spent: 59 }), restSays({ ...s, zips: 0, spent: 61, broken: ["x.zip"] })], [[], []], "nothing says that they can go while one is not read");
  assert.equal(brokenSays(["takeout-1.zip"]), "takeout-1.zip is broken. Download it from Google again.");
  assert.equal(brokenSays(["a.zip", "b.zip"]), "2 files are broken. Download them from Google again: a.zip, b.zip.");
  assert.deepEqual([sizeSays(4000, 3000, 3.2e6), sizeSays(0, 0, 900)], ["4,000 x 3,000, 3 MB", "1 KB"]);
  assert.deepEqual([momentSays(all[0]), momentSays(all[7]), monthSays("2024-08"), monthSays("")], ["17 August 2024, 18:00", "No date", ["August", "2024"], ["No date", ""]]);
  assert.ok(isFilm("a.MOV") && !isFilm("a.jpg"));
});

test("the buttons of a month say how many they take", () => {
  assert.deepEqual([takesSays("Delete", 1200, false), takesSays("Keep", 9, true), takesSays("Delete", 1, true), takesSays("Keep", 1, false)], ["Delete all 1,200", "Keep the other 9", "Delete the other one", "Keep it"]);
});

test("a better one takes the place of his only when both are photos or both are films", () => {
  const i = (rel, twin) => ({ ...all[0], rel, twin });
  assert.deepEqual([i("a.jpg", { rel: "b.heic", sure: true, larger: true }), i("a.mov", { rel: "a.jpg", sure: true, larger: true }), i("a.jpg", { rel: "a.jpg", sure: true, larger: false }), i("a.jpg", null)].map(canReplace), [true, false, false, false]);
  assert.deepEqual(parts([1, 2, 3, 4, 5], 2), [[1, 2], [3, 4], [5]]);
  assert.equal(betterSays({ n: 4812, before: 9.1e9, after: 23.1e9 }), "Your old ones, 9.1 GB, wait 7 days in the bin. Photos then takes 14.0 GB more.");
  assert.equal(doubtSays(1), "1 is not surely the same. It waits in Review, marked \"You may have this\".");
});
