import test from "node:test";
import assert from "node:assert/strict";
import { about, launcher, marked, parts, SAID } from "../src/lib/pc/app-rows.ts";

const row = (name, more = {}) => ({ id: name, name, version: "1.0", publisher: "Example", size: null, game: false, kind: "app", open: true, uninstall: true, from: "", tool: false, gone: false, hidden: false, icon: null, ...more });

test("each app stands in one section: apps, games, the command line, or hidden", () => {
  const p = parts([row("Paint"), row("Kart", { game: true }), row("uv", { tool: true, game: true }), row("Old", { hidden: true, game: true }), row("Rustup", { tool: true, hidden: true }), row("Hub", { gone: true })]);
  assert.deepEqual([p.apps, p.games, p.tools, p.hidden].map((l) => l.map((a) => a.name)), [["Paint", "Hub"], ["Kart"], ["uv"], ["Old", "Rustup"]]);
});

test("the line under a name says what it is", () => {
  assert.equal(about(row("Paint")), "Example · 1.0");
  assert.equal(about(row("uv", { tool: true, publisher: "" })), "Command line tool · 1.0");
  assert.equal(about(row("Kart", { from: "epic", publisher: "", version: "" })), "Epic");
  assert.equal(about(row("Tiles", { from: "folder", publisher: "", version: "" })), "");
  assert.match(about(row("Hub", { gone: true })), /gone/);
  assert.equal(launcher("seen"), "");
});

test("a choice changes each row of that name, and only a leftover goes off the list", () => {
  const all = [row("Paint"), row("Paint", { id: "s:Paint" }), row("Hub", { gone: true }), row("Hub", { id: "2" })];
  assert.deepEqual(marked(all, "Paint", "game").map((a) => a.game), [true, true, false, false]);
  assert.deepEqual(marked(all, "Paint", "hide").map((a) => a.hidden), [true, true, false, false]);
  assert.deepEqual(marked(all, "Hub", "out").map((a) => a.id), ["Paint", "s:Paint", "2"]);
  assert.equal(all[0].game, false); // the old list is kept, for a choice that was not saved
  for (const what of ["game", "not-game", "hide", "out"]) assert.ok(SAID[what].back, what);
});
