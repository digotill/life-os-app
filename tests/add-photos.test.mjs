// The line after "Add photos": how many, which days, and what did not come.
import { test } from "node:test";
import assert from "node:assert/strict";
import { addedSays, bothSays, laterSays, NOTHING, unsureSays } from "../src/lib/media/add-logic.ts";

const put = (day, sure = true) => ({ path: `C:/Photos/${day}.jpg`, day, sure });
const got = (more) => ({ ...NOTHING, undo: 1, ...more });
const say = (d) => d;

test("the end line says how many came and to which days", () => {
  assert.equal(addedSays(got({ files: [put("2024-03-05")] }), say), "1 photo added to 2024-03-05.");
  assert.equal(addedSays(got({ files: [put("2024-03-06"), put("2024-03-05"), put("2024-03-05")] }), say), "3 photos added to 2024-03-05 and 2024-03-06.");
  assert.equal(addedSays(got({ files: [put("2024-03-06"), put("2020-01-01"), put("2024-03-05")], same: 2 }), say, "Sea"), "3 photos added to Sea, their months, from 2020-01-01 to 2024-03-06. 2 were there already.");
});

test("it says what did not come, and why", () => {
  assert.equal(addedSays(got({ same: 1 }), say), "It is there already.");
  assert.equal(addedSays(got({ same: 1200 }), say), "All 1,200 are there already.");
  assert.equal(addedSays(got({ left: 1, why: "The disk is full" }), say), "1 was left out. The disk is full.");
  assert.equal(addedSays(got({ stopped: true, files: [put("2024-03-05")] }), say), "Stopped. 1 photo added to 2024-03-05.");
  assert.equal(addedSays(got({ stopped: true }), say), "Stopped. Nothing was added.");
  assert.equal(addedSays(got({}), say), "There is no photo or film in it.");
});

test("files, links and folders that stay out are counted", () => {
  assert.equal(addedSays(got({ others: 40, kinds: ["mts", "avi"] }), say), "40 files stayed out: .avi, .mts.");
  assert.equal(addedSays(got({ same: 3, others: 1, kinds: ["avi"] }), say), "3 were there already. 1 file stayed out: .avi.");
  assert.equal(addedSays(got({ files: [put("2024-03-05")], others: 1, kinds: ["dng"], links: 1, folders: 2 }), say), "1 photo added to 2024-03-05. 1 file stayed out: .dng. 2 folders could not be opened. 1 link stayed out.");
});

test("after the next PIN it says how far a private add came", () => {
  assert.equal(laterSays({ cut: null, twice: 0 }), "");
  assert.equal(laterSays({ cut: [400, 1000], twice: 0 }), "400 of 1,000 were added before it locked. Add them again for the rest.");
  assert.equal(laterSays({ cut: [1000, 1000], twice: 0 }), "All 1,000 were added before it locked.");
  assert.match(laterSays({ cut: [0, 0], twice: 0 }), /Nothing was added/);
});

test("only inside Private it says that a photo is in both parts", () => {
  assert.equal(bothSays(0), "");
  assert.equal(bothSays(2), "2 of them are in your open photos too.");
  assert.equal(laterSays({ cut: null, twice: 1 }), "1 photo that you added to your open photos is hidden here too.");
});

test("one without a sure date is told", () => {
  assert.equal(unsureSays([put("2024-03-05")]), "");
  assert.match(unsureSays([put("2024-03-05", false), put("2024-03-05")]), /^One has no sure date/);
  assert.match(unsureSays([put("2024-03-05", false), put("2024-03-06", false)]), /^2 have no sure date/);
});

test("photos you had already say that they are in the album now", () => {
  assert.equal(addedSays(got({ same: 3, joined: 3 }), say, "Summer"), "3 photos that you had already are in Summer now.");
  assert.equal(addedSays(got({ files: [put("2024-03-05")], same: 3, joined: 1 }), say, "Summer"), "1 photo added to Summer, 2024-03-05. 1 photo that you had already is in Summer now. 2 were there already.");
});
