// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { townOf, visibleAreas, isOff, move, strings, shownCals, blurOf, PILL_BLURS, withPending } from "../src/lib/prefs-logic.ts";

const areas = [
  { id: "life", subs: [{ href: "/travel" }, { href: "/papers" }] },
  { id: "mind", subs: [{ href: "/journal" }] },
];

test("the room above a group stays when its first name is off", () => {
  const all = [{ id: "overview", subs: [{ href: "/" }] }, { id: "a", gap: true, subs: [{ href: "/a" }] }, { id: "b", subs: [{ href: "/b" }] }, { id: "c", subs: [{ href: "/c" }] }, { id: "d", gap: true, subs: [{ href: "/d" }] }];
  const gaps = (hidden) => visibleAreas(all, hidden).filter((x) => x.gap).map((x) => x.id);
  assert.deepEqual(gaps([]), ["a", "d"]);
  assert.deepEqual(gaps(["a"]), ["b", "d"]);
  assert.deepEqual(gaps(["a", "b", "c"]), ["d"], "a group that is gone leaves one gap, not two");
});

test("hidden pages and areas leave the bar", () => {
  assert.equal(visibleAreas(areas, []).length, 2);
  assert.deepEqual(visibleAreas(areas, ["/papers"])[0].subs.map((s) => s.href), ["/travel"]);
  assert.deepEqual(visibleAreas(areas, ["life"]).map((a) => a.id), ["mind"]);
});

test("an area with every sub-page hidden disappears", () => {
  assert.deepEqual(visibleAreas(areas, ["/journal"]).map((a) => a.id), ["life"]);
});

test("isOff covers pages, areas, and leaves Overview and Settings alone", () => {
  assert.equal(isOff(areas, ["/papers"], "/papers"), true);
  assert.equal(isOff(areas, ["/papers"], "/travel"), false);
  assert.equal(isOff(areas, ["life"], "/life/travel/x"), true);
  assert.equal(isOff(areas, ["/journal"], "/journal"), true);
  assert.equal(isOff(areas, ["life", "mind"], "/"), false);
  assert.equal(isOff(areas, ["life"], "/settings"), false);
});

test("move clamps and copies", () => {
  const l = ["a", "b", "c"];
  assert.deepEqual(move(l, 0, 2), ["b", "c", "a"]);
  assert.deepEqual(move(l, 2, -5), ["c", "a", "b"]);
  assert.deepEqual(move(l, 9, 0), l);
  assert.deepEqual(l, ["a", "b", "c"]);
});

test("strings ignores a bad hand edit", () => {
  assert.deepEqual(strings(["a", 1, null, "b"]), ["a", "b"]);
  assert.deepEqual(strings("x"), []);
});

test("a switched-off calendar is dropped but the main one stays", () => {
  const cals = [{ id: "me", primary: true }, { id: "uni", primary: false }, { id: "bday", primary: false }];
  assert.deepEqual(shownCals(cals, ["uni", "me"]).map((c) => c.id), ["me", "bday"]);
});

test("text size keeps to its steps", async () => {
  const { textSize } = await import("../src/lib/prefs-logic.ts");
  assert.equal(textSize(1.1), 1.1);
  assert.equal(textSize(1.25), 1.25);
  assert.equal(textSize(3), 1);
  assert.equal(textSize("1.1"), 1);
  assert.equal(textSize(undefined), 1);
});

test("speed and background keep to their choices", async () => {
  const { speedOf, rateOf } = await import("../src/lib/prefs-logic.ts"), { backgroundOf } = await import("../src/lib/look/wall-logic.ts");
  assert.equal(speedOf("calm"), "calm");
  assert.equal(speedOf(undefined), "normal");
  // a file from before the names: each choice keeps its name, so his Normal (1) is the new Normal
  assert.deepEqual([1.4, 1, 0.7, 5, "1"].map(speedOf), ["calm", "normal", "quick", "normal", "normal"]);
  assert.equal(rateOf("normal"), 0.714);
  assert.equal(rateOf("quick"), 1);
  assert.equal(rateOf("calm"), 0.526);
  assert.equal(backgroundOf("grain"), "grain");
  assert.equal(backgroundOf("animals"), "tint"); // taken out 2026-12-22
  assert.equal(backgroundOf("lava"), "plain");
});

test("the font is Gaegu until one of the list is saved, and each has its files, its lines in the CSS and a place in settings.rs", async () => {
  const { FONTS, fontOf, facesOf } = await import("../src/lib/look/font-logic.ts"), { existsSync, readFileSync } = await import("node:fs");
  assert.deepEqual([undefined, "arial", "comic"].map(fontOf), ["gaegu", "gaegu", "comic"]);
  assert.deepEqual(facesOf("comic"), ['400 16px "Life Comic"', '700 16px "Life Comic"']);
  const at = (p) => new URL(`../${p}`, import.meta.url), css = readFileSync(at("src/lib/look/fonts.css"), "utf8"), rust = readFileSync(at("src-tauri/src/settings.rs"), "utf8").match(/const FONTS[^;]*;/)[0];
  for (const f of FONTS) {
    assert.ok(rust.includes(`"${f.id}"`), f.id);
    if (!f.file) continue;
    assert.ok(css.includes(`:root[data-font="${f.id}"] { --sans: "${f.family}"`), f.id);
    for (const w of [400, 700]) assert.ok(existsSync(at(`src/lib/look/fonts/${f.file}-${w}.woff2`)), f.id);
  }
});

test("the blur behind the pill is Auto until one of its names is saved", () => {
  for (const b of PILL_BLURS) assert.equal(blurOf(b.v), b.v);
  for (const v of [undefined, null, true, "glass", "Windows"]) assert.equal(blurOf(v), "auto");
});

test("an older answer does not undo a change that is still on its way", () => {
  const file = { glass: false, menu: "top", dictation_model: "x" };
  assert.deepEqual(withPending(file, new Map([["glass", { v: true }]])), { glass: true, menu: "top", dictation_model: "x" });
  assert.deepEqual(withPending(file, new Map()), file);
});

test("the town is the name from Settings, else the first city of Updates, and one that was taken out stays out", () => {
  const cities = [{ name: "London" }, { name: "Lisbon" }];
  assert.equal(townOf({ updates_cities: cities }), "London");
  assert.equal(townOf({ updates_cities: cities, weather_town: " Leeds " }), "Leeds");
  assert.equal(townOf({ updates_cities: cities, weather_town: "" }), "");
  assert.deepEqual([{}, { updates_cities: [] }, { updates_cities: "x" }, { updates_cities: [5] }].map(townOf), ["", "", "", ""]);
});
