import test from "node:test";
import assert from "node:assert/strict";
import { fresh, lastly, middle, note, pick, question, sinceWhen, sortOf, spent, upTo, why, waiting } from "../src/lib/pc/apps-logic.ts";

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

test("the largest app is first, unless another sort was kept", () => {
  assert.deepEqual(["size", "name", "time", undefined, "date"].map(sortOf), ["size", "name", "time", "size", "size"]);
  const all = ["A", "B", "C", "D"].map((n) => app(n)), used = { [all[1].id]: { secs: 50, week: 0, last: "2026-12-01" }, [all[2].id]: { secs: 900, week: 0, last: "" }, [all[3].id]: { secs: 50, week: 0, last: "2026-12-20" } };
  assert.deepEqual(pick(all, "", "time", used).map((x) => x.name), ["C", "D", "B", "A"]);
});

test("the time on a row is short, and says when it was last", () => {
  const u = (secs) => spent({ secs, week: 0, last: "" });
  assert.deepEqual([spent(undefined), u(59), u(60), u(3569), u(3570), u(96_300), u(4_500_000)], ["", "", "1 min", "59 min", "1 h", "27 h", "1,250 h"]);
  assert.deepEqual(["", "2026-12-27", "2026-12-26", "2026-12-21", "2026-12-20", "2025-12-20"].map((d) => lastly(d, "2026-12-27")), ["", "Today", "Yesterday", "6 days ago", "20 Dec", "20 Dec 2025"]);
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

test("the time of the apps says since when it counts, for a month", () => {
  assert.deepEqual(["", "2026-12-27", "2026-12-20", "2026-11-27", "2026-11-20"].map((d) => sinceWhen(d, "2026-12-27")), ["The time starts to count today", "since today", "since 20 Dec", "since 27 Nov", ""]);
});

test("the line about new versions says what still waits when they update by themselves", () => {
  const i = (more = {}) => ({ id: "x", name: "X", version: "1", available: "2", held: false, running: false, admin: false, ok: null, result: "", ...more });
  assert.equal(waiting([], true), "");
  assert.equal(waiting([i({ ok: true }), i({ held: true })], true), "");
  assert.equal(waiting([i(), i({ admin: true })], false), "2 have a new version.");
  assert.equal(waiting([i({ admin: true }), i({ running: true }), i()], true), "3 have a new version: 1 needs your yes, 1 once closed.");
  assert.equal(waiting([i()], true), "1 has a new version.");
  assert.equal(waiting([i({ admin: true }), i({ running: true })], false), "2 have a new version: 1 once closed.");
});
