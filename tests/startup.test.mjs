import { test } from "node:test";
import assert from "node:assert/strict";
import { advice, byApp, find, inPlace, lineOf, starting, stateOf, windowless } from "../src/lib/pc/startup-logic.ts";
import { sayWhat, whatIs } from "../src/lib/pc/what.ts";

const row = (name, more = {}) => ({ id: `run:${name}`, key: name, app: "", name, maker: "", place: "user", on: true, locked: "", gone: false, ...more });
const names = (rows) => rows.map((r) => r.name);

test("each entry stands on its app, and what belongs to none stands apart", () => {
  const all = [row("Steam", { app: "a" }), row("Steam helper", { app: "a", on: false }), row("Paint", { app: "b", place: "none", on: false }), row("Windows Security", { place: "all", locked: "Needs admin" }), row("Dropbox", { app: "c", place: "all", locked: "Needs admin" }),
    row("Deno", { app: "d", place: "none", on: false, locked: "No window to open" }), row("Part", { app: "gone", place: "none", on: false, locked: "No window to open" }), row("Old desk", { app: "hidden" }), row("Updater", { place: "service", locked: "Needs admin" })];
  const { by, rest } = byApp(all, new Set(["a", "b", "c", "d"]));
  assert.deepEqual([...by].map(([id, l]) => [id, names(l)]), [["a", ["Steam", "Steam helper"]], ["b", ["Paint"]], ["c", ["Dropbox"]], ["d", ["Deno"]]]);
  assert.deepEqual(names(rest), ["Windows Security", "Old desk", "Updater"], "an app that is hidden keeps its switch, a part with nothing to start has none");
  assert.equal(names(rest).length + [...by.values()].flat().length + 1, all.length);
  assert.deepEqual(names(all.filter(windowless)), ["Deno", "Part"]);
});

test("what starts at sign-in leaves out the background, and keeps one whose file is gone", () => {
  assert.deepEqual(names(starting([row("Steam"), row("Paint", { on: false }), row("Old", { on: false, gone: true }), row("Sound", { place: "all", on: false, gone: true, locked: "Needs admin" }), row("Updater", { place: "service" }), row("Edge", { place: "task" })])), ["Steam", "Old"]);
});

test("a row without a switch says who set it, and two entries of one app say their names", () => {
  const all = [row("Security", { place: "all", locked: "Needs admin" }), row("Sound", { place: "all", on: false, locked: "Needs admin" }), row("Defender", { place: "app", on: false, locked: "Part of Windows" }), row("Box", { place: "app", locked: "Set by a policy" }), row("Updater", { place: "service", locked: "Needs admin" })];
  assert.deepEqual(all.map(stateOf), ["On, for everyone", "Off, for everyone", "Off, part of Windows", "On, set by a policy", "On, in the background"]);
  assert.equal(lineOf(row("Steam"), "Steam"), "Starts with Windows");
  assert.equal(lineOf(row("Steam helper"), "Steam"), "Steam helper starts with Windows");
  assert.equal(lineOf(all[0], "Security"), "Starts with Windows: on, for everyone");
  assert.equal(lineOf(row("Old", { place: "service", locked: "Needs admin", gone: true }), "Old"), "Starts with Windows: its file is gone");
});

test("the search looks in the name, the maker and what it is", () => {
  const all = [row("Discord"), row("Steam"), row("Notes", { maker: "Example Night Ltd" })];
  assert.deepEqual(names(find(all, " CALLS ")), ["Discord"]);
  assert.deepEqual(names(find(all, "night notes")), ["Notes"]);
  assert.deepEqual(names(find(all, "")), names(all));
});

test("a switch leaves the row in its place, a new app starts the order again", () => {
  const order = ["b", "a", "c"];
  assert.deepEqual(names(inPlace(order, [row("a"), row("b"), row("c")])), ["b", "a", "c"]);
  assert.deepEqual(names(inPlace(order, [row("a"), row("c")])), ["a", "c"]); // one was taken out
  assert.deepEqual(names(inPlace(order, [row("d"), row("a"), row("b")])), ["d", "a", "b"]);
});

test("what an app is comes from whole words, the longest name wins", () => {
  assert.match(sayWhat("Microsoft OneDrive", "Microsoft Corporation"), /OneDrive files/);
  assert.match(sayWhat("Microsoft Edge Update Service (edgeupdate)"), /up to date/);
  assert.match(sayWhat("MicrosoftEdgeUpdateTaskMachineCore"), /Edge up to date/);
  assert.match(sayWhat("CustomCursor"), /mouse arrow/);
  assert.match(sayWhat("Claude Code", "Anthropic"), /terminal/);
  assert.match(sayWhat("Python 3.13.2 (64-bit)", "Python Software Foundation"), /Python/);
  assert.match(sayWhat("Microsoft Visual Studio Code (User)", "Microsoft Corporation"), /code/);
  assert.match(sayWhat("Git", "The Git Development Community"), /versions/);
  assert.match(sayWhat("Paint", "Microsoft Corporation"), /Draws/);
  assert.equal(whatIs("GitKraken"), null);
  assert.equal(whatIs("Paint Notes"), null);
  assert.equal(whatIs("Steamy Cooking"), null);
  assert.equal(sayWhat("Tidy", "Example Ltd."), "Made by Example Ltd.");
  assert.equal(sayWhat("Tidy"), "Life OS does not know this one.");
});

test("advice only for an app that is on and has a switch", () => {
  assert.equal(advice(row("Discord")).safe, true);
  assert.match(advice(row("OneDrive")).text, /^Better on\. Your Life OS files/);
  for (const r of [row("Discord", { on: false }), row("Discord", { gone: true }), row("Discord", { locked: "Needs admin" }), row("Tidy"), row("Python")]) assert.equal(advice(r), null);
});
