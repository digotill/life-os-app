import test from "node:test";
import assert from "node:assert/strict";
import { fresh, middle, note, pick, question, sortOf, upTo, why } from "../src/lib/pc/apps-logic.ts";

const up = (id, more = {}) => ({ id, name: id, version: "1", available: "2", held: false, running: false, admin: false, ok: null, result: "", ...more });
const app = (name, more = {}) => ({ id: name, name, version: "1", publisher: "", size: null, game: false, kind: "app", open: true, uninstall: true, ...more });

test("a new version stands at its row, and one without a row gets its own", () => {
  const app = (name, winget = "") => ({ id: name, name, by: winget && "winget", winget });
  const f = fresh({ items: [up("A.New"), up("A.Twice"), up("A.Done", { ok: true }), up("A.Failed", { ok: false }), up("A.Held", { held: true }), up("A.Lost"), up("A.LostHeld", { held: true })], apps: [app("New", "A.New"), app("Twice", "A.Twice"), app("Twice too", "A.Twice"), app("Done", "A.Done"), app("Failed", "A.Failed"), app("Held", "A.Held"), app("Photos")] });
  assert.deepEqual([...f.by.keys()], ["New", "Twice", "Twice too", "Failed", "Held"], "a row on hold keeps its way back");
  assert.deepEqual(f.other.map((i) => i.id), ["A.Lost", "A.LostHeld"], "one on hold keeps its way back here too");
  assert.equal(fresh({ items: [] }).by.size, 0); // a list from before
});

test("an update says one thing, the last result first", () => {
  assert.equal(note(up("a")), "");
  assert.match(note(up("a", { running: true, admin: true })), /running/);
  assert.match(note(up("a", { admin: true })), /yes/);
  assert.equal(note(up("a", { ok: false, result: "The disk is full.", running: true })), "The disk is full.");
});

test("the app list searches words and sorts, sizes nobody knows last", () => {
  const all = [app("Kart Night", { game: true, size: 5 }), app("Notes", { publisher: "Example Night Ltd", size: 9 }), app("Paint", { kind: "store" })];
  const names = (...a) => pick(all, ...a).map((x) => x.name);
  assert.deepEqual(names("night", "name"), ["Kart Night", "Notes"]);
  assert.deepEqual(names("  NIGHT kart ", "name"), ["Kart Night"]);
  assert.deepEqual(names("pictures draws", "name"), ["Paint"], "also by what it is");
  assert.deepEqual(names("", "size"), ["Notes", "Kart Night", "Paint"]);
  assert.equal(all[0].name, "Kart Night"); // the list itself keeps its order
});

test("the sort by the day of the install is gone, and a kept one is by size", () => {
  assert.deepEqual(["size", "name", "date", undefined, "x"].map(sortOf), ["size", "name", "size", "name", "name"]);
});

test("a row says why the search found it, when its name does not", () => {
  assert.match(why(app("Paint"), "pictures"), /pictures/);
  assert.equal(why(app("Paint"), "PAI"), "");
  assert.equal(why(app("Paint"), ""), "");
});

test("a section begins when the one above it is whole", () => {
  assert.deepEqual(upTo([10, 5, 8], 28), [10, 5, 8]);
  assert.deepEqual(upTo([10, 5, 8], 12), [10, 2, -1]);
  assert.deepEqual(upTo([10, 5, 8], 10), [10, -1, -1]);
  assert.deepEqual(upTo([], 28), []);
});

test("the question says who uninstalls it", () => {
  assert.match(question(app("a")), /own uninstaller/);
  assert.match(question(app("a", { kind: "store" })), /Windows takes it away at once, with what it saved/); // no other window opens
  assert.match(question(app("a", { kind: "epic" })), /Epic/);
});

test("a long version is cut in the middle, a short one stays whole", () => {
  assert.equal(middle("1.42.3"), "1.42.3");
  assert.equal(middle("26.10.24.11"), "26.10.24.11"); // as long as it may be
  assert.equal(middle("17.15.0-preview.20261222"), "17.15…61222");
  assert.equal(middle("17.15.0-preview.20261222").length, 11);
  assert.equal(middle(""), "");
});
