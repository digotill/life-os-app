// Sections of one's own: how they come into the menu, what is understood in the one field, and what stays hidden.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { AREAS, HOMES, PAGES, areaOf, setOwn, titleOf } from "../src/lib/nav.ts";
import { ICONS, iconOf } from "../src/lib/own/icons.ts";
import { bareOf, cardName, endOf, hideWish, KINDS, siteOf, sizeSays, wides, wish } from "../src/lib/own/logic.ts";
import { hiddenAfter, hiddenNames, isOff } from "../src/lib/prefs-logic.ts";
import { hiddenNow } from "../src/lib/moved.ts";

const rust = (f) => fs.readFileSync(new URL(`../src-tauri/src/${f}.rs`, import.meta.url), "utf8");

test("a section stands under its name in the menu, or has one of its own, and goes without a trace", () => {
  const names = AREAS.map((a) => a.label), pages = PAGES.length, pc = AREAS.find((a) => a.id === "pc").subs.map((s) => s.label);
  setOwn([{ id: "installers", name: "Installers", under: "PC" }, { id: "plants", name: "Plants", under: "" }, { id: "seeds", name: "Seeds", under: "plants" }]);
  assert.deepEqual(AREAS.find((a) => a.id === "pc").subs.map((s) => s.label), [...pc.slice(0, -1), "Installers", "Settings"], "Settings stays last");
  assert.deepEqual(AREAS.find((a) => a.label === "Plants").subs.map((s) => s.href), ["/own/plants", "/own/seeds"], "one can stand under another");
  assert.equal(areaOf("/own/installers").id, "pc");
  assert.equal(titleOf("/own/installers"), "Installers · Life OS");
  setOwn([]);
  assert.deepEqual([AREAS.map((a) => a.label), PAGES.length, AREAS.find((a) => a.id === "pc").subs.map((s) => s.label)], [names, pages, pc]);
});

test("a hidden section stays hidden, also when its name is another one", () => {
  setOwn([{ id: "plants", name: "Plants", under: "" }]);
  const a = AREAS.find((a) => a.label === "Plants"), hidden = hiddenNow(hiddenAfter(AREAS, [], a.id, true));
  assert.ok(isOff(AREAS, hidden, "/own/plants"));
  setOwn([{ id: "plants", name: "Garden", under: "" }]);
  assert.ok(isOff(AREAS, hidden, "/own/plants"));
  assert.deepEqual(hiddenNames(AREAS, hidden).map((n) => n.label), ["Garden"]);
  setOwn([]);
});

test("the one field understands a new section and leaves the rest alone", () => {
  const is = (q, name, under) => assert.deepEqual(wish(q, HOMES), { name, under }, q);
  is("make a new subsection in PC and call it installers", "Installers", "PC");
  is("make a section in PC for my installers", "Installers", "PC");
  is("Jarvis, add a tab called Plants", "Plants", "");
  is("create a new tab for recipes under Life.", "Recipes", "Life");
  is("new section", "", "");
  for (const q of ["milk", "add a tab of paracetamol to shopping list for tomorrow and call the pharmacy", "section 4 of the essay", "make dinner"]) assert.equal(wish(q, HOMES), null, q);
  const names = [{ what: "music", label: "Music", off: false }, { what: "games", label: "Games", off: true }];
  assert.equal(hideWish("hide Music", names).off, true);
  assert.equal(hideWish("show the games page again", names).what, "games");
  for (const q of ["show music", "hide games", "hide the body", "show"]) assert.equal(hideWish(q, names), null, q);
});

test("each kind and each icon that the page offers is known to Rust and to Jarvis", () => {
  const kinds = /KINDS: \[[^\]]*\] = \[([^\]]*)\]/.exec(rust("sections"))[1].match(/\w+/g);
  assert.deepEqual(KINDS.map((k) => k.v).sort(), kinds.sort());
  for (const [k, d] of Object.entries(ICONS)) { assert.ok(d, k); assert.ok(rust("jarvis_do").includes(k), `${k} is not in the words for Jarvis`); }
  assert.equal(iconOf("", "Installers"), "puzzle");
  assert.equal(iconOf("map", "Installers"), "map");
  assert.equal(iconOf("nonsense", "Zzz"), "box");
});

test("files, links and places read well", () => {
  assert.deepEqual([endOf("OBS-31.0-Setup.EXE"), bareOf("OBS-31.0-Setup.EXE"), endOf("Fonts")], ["exe", "OBS-31.0-Setup", ""]);
  assert.deepEqual([500, 1_650_000, 141_000_000].map(sizeSays), ["500 B", "1.6 MB", "134 MB"]);
  assert.equal(siteOf("https://www.7-zip.org/a"), "7-zip.org");
  // A card is never without a name.
  assert.deepEqual([["Router", "http://192.168.1.1/"], ["", "http://192.168.1.1/"], ["", "http://192.168.1.1:8080/admin?tab=wifi"], ["", "https://www.example.com/a%20b/"], ["", "steam://run/4"], ["", "not a link"], ["", "", "Only words"]].map(cardName),
    ["Router", "192.168.1.1", "192.168.1.1:8080/admin?tab=wifi", "example.com/a b", "run/4", "not a link", "Only words"]);
  assert.deepEqual(wides(["files", "list", "notes", "numbers", "table"]), [true, false, false, true, true]);
});
