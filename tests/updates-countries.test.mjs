// The countries whose home news Updates shows (src/lib/updates/countries.ts). Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { COUNTRIES, countriesOf, countriesSay, FIRST_COUNTRIES, flipCountry, partOf } from "../src/lib/updates/countries.ts";
import { blank, lacks, missing, newsOf, stateOf, storiesOf, trim } from "../src/lib/updates/logic.ts";
import { partsOf, shortList } from "../src/lib/updates/topics.ts";

const s = (id, topic = "") => ({ id, line: id, topic, url: "", source: "Sample" });
const page = (more = {}) => ({ ...blank("2026-12-22"), waiting: [], ...more });

test("the page and the engine know the same countries, their parts and the first two", () => {
  const rust = readFileSync(new URL("../src-tauri/src/updates/countries.rs", import.meta.url), "utf8");
  assert.deepEqual([...rust.matchAll(/Country \{ id: "(\w+)", part: "(\w+)", name: "([^"]+)"/g)].map((m) => m.slice(1)), COUNTRIES.map((c) => [c.id, partOf(c.id), c.label]));
  assert.deepEqual([...rust.match(/const FIRST[^=]*= \[([^\]]*)\]/)[1].matchAll(/"(\w+)"/g)].map((m) => m[1]), FIRST_COUNTRIES);
});

test("the setting is read without fear, and there is always one and never a fourth", () => {
  assert.deepEqual([countriesOf(undefined), countriesOf([]), countriesOf(["us", "us", 3, "xx"]), countriesOf(["us", "fr", "de", "pt"])], [FIRST_COUNTRIES, FIRST_COUNTRIES, ["us"], ["us", "fr", "de"]]);
  assert.deepEqual([flipCountry(["br", "gb"], "us"), flipCountry(["br", "gb"], "br"), flipCountry(["us"], "us"), flipCountry(["us", "fr", "de"], "pt")], [["br", "gb", "us"], ["gb"], ["us"], ["us", "fr", "de"]]);
  assert.equal(countriesSay(["gb", "fr", "de"]), "Three are the most. Turn one off to choose another. Headlines from France and Germany stay in their own language.");
  assert.equal(countriesSay(FIRST_COUNTRIES), "One to three.");
});

test("the news shows the chosen countries in their order, and an old page keeps its two", () => {
  const e = page({ made: ["one", "world", "brazil", "uk"], one: s("o"), uk: [s("u1")], brazil: [s("b1")], home: [{ id: "us", stories: [s("a1"), s("a2"), s("a3")] }] });
  assert.deepEqual(newsOf(["us", "gb"]), [["us", "US"], ["uk", "UK"], ["world", "World"]]);
  const t = trim(e, [], ["us", "gb"]);
  assert.deepEqual([storiesOf(t, "us").map((x) => x.id), storiesOf(t, "uk").length, storiesOf(t, "brazil").length, stateOf(t, "us"), stateOf(t, "fr")], [["a1", "a2"], 1, 0, "full", ""]);
  assert.deepEqual([storiesOf(trim(e), "uk").length, storiesOf(trim(e), "brazil").length, storiesOf(trim(e), "us").length], [1, 1, 0]);
  assert.equal(trim({ ...e, one: undefined }, [], ["us"]).one.id, "a1", "a quiet world leaves the big place to home");
  assert.equal(storiesOf(trim({ ...e, home: [{ id: "us", stories: [s("a1", "US")] }] }, ["US"], ["us"]), "us").length, 0, "less of this");
});

test("a country that was chosen later is missing, and only a chosen one is named when it did not come", () => {
  const e = page({ made: ["one", "world", "brazil", "uk"], failed: ["us", "fr", "PBS"] });
  assert.deepEqual([partsOf(["news"], ["us"]), lacks(e, ["news"], ["gb", "us"]), lacks(e, ["news"]), lacks(e, ["ai"], ["us"])], [["one", "world", "us"], ["us"], [], ["ai"]]);
  assert.equal(missing(e, ["us"]), "Not here today: news from the US. No answer from PBS.");
  assert.equal(shortList(["anime", "de"]), "Anime and News from Germany");
});
