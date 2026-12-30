import { test } from "node:test";
import assert from "node:assert/strict";
import { byApp, find, inPlace, keep, starters, windowless } from "../src/lib/pc/startup-logic.ts";
import { sayWhat, whatIs } from "../src/lib/pc/what.ts";

const row = (name, more = {}) => ({ id: `run:${name}`, key: name, app: "", name, maker: "", place: "user", on: true, locked: "", asks: false, gone: false, ...more });
const names = (rows) => rows.map((r) => r.name);

test("each entry stands on its app, and what belongs to none stands apart", () => {
  const all = [row("Steam", { app: "a" }), row("Steam helper", { app: "a", on: false }), row("Paint", { app: "b", place: "none", on: false }), row("Windows Security", { place: "all", asks: true }), row("Dropbox", { app: "c", place: "all", asks: true }),
    row("Deno", { app: "d", place: "none", on: false, locked: "No window to open" }), row("Part", { app: "gone", place: "none", on: false, locked: "No window to open" }), row("Old desk", { app: "hidden" }), row("Updater", { place: "service", asks: true })];
  const { by, rest } = byApp(all, new Set(["a", "b", "c", "d"]));
  assert.deepEqual([...by].map(([id, l]) => [id, names(l)]), [["a", ["Steam", "Steam helper"]], ["b", ["Paint"]], ["c", ["Dropbox"]], ["d", ["Deno"]]]);
  assert.deepEqual(names(rest), ["Windows Security", "Old desk", "Updater"], "an app that is hidden keeps its switch, a part with nothing to start has none");
  assert.equal(names(rest).length + [...by.values()].flat().length + 1, all.length);
  assert.deepEqual(names(all.filter(windowless)), ["Deno", "Part"]);
});

test("what starts with Windows, by app: what opens, the helpers, what is off, and nothing that nobody can change", () => {
  const all = [row("Steam", { app: "a" }), row("Dropbox", { app: "b", place: "all" }), row("Dropbox Updater Service", { app: "b", place: "service" }), row("Google Updater", { place: "service" }), row("Old", { on: false, gone: true }),
    row("Vantage", { place: "service", locked: "Part of its app" }), row("Paint", { app: "c", place: "none", on: false }), row("Radeon", { place: "all", on: false }), row("Just off", { on: false })];
  const names = new Map([["a", "Steam"], ["b", "Dropbox"], ["c", "Paint"]]), of = (l) => l.map((g) => [g.name, g.entries.length]);
  const got = starters(all, names, new Set(["Just off"]));
  assert.deepEqual(of(got.opens), [["Dropbox", 2], ["Just off", 1], ["Steam", 1]], "one that was switched off just now keeps its place");
  assert.deepEqual(of(got.helpers), [["Google Updater", 1]]);
  assert.deepEqual(of(got.off), [["Old", 1], ["Radeon", 1]]);
});

test("the search looks in the app, its entries, the maker and what it is", () => {
  const all = starters([row("Discord"), row("Steam"), row("Notes", { maker: "Example Night Ltd" }), row("Helper", { app: "x" })], new Map([["x", "Mouse Desk"]]), new Set()).opens;
  assert.deepEqual(find(all, " CALLS ").map((g) => g.name), ["Discord"]);
  assert.deepEqual(find(all, "night notes").map((g) => g.name), ["Notes"]);
  assert.deepEqual(find(all, "helper").map((g) => g.name), ["Mouse Desk"]);
  assert.equal(find(all, "").length, 4);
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

test("better on: only for one that is on, that has a reason to stay", () => {
  assert.match(keep(row("OneDrive")), /^Your Life OS files/);
  for (const r of [row("Discord"), row("OneDrive", { on: false }), row("OneDrive", { gone: true }), row("Tidy")]) assert.equal(keep(r), "");
});
