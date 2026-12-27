// The topics of the page Updates (src/lib/updates/topics.ts) and what the page says about each. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { FIRST, flip, offOf, partsOf, shortList, slotOf, topicsOf, TOPICS } from "../src/lib/updates/topics.ts";
import { blank, lacks, missing, notDone, quiet, topicState, trim } from "../src/lib/updates/logic.ts";
import { DRAWN } from "../src/lib/icons/drawings.ts";

const rust = readFileSync(new URL("../src-tauri/src/updates/topics.rs", import.meta.url), "utf8");
const list = (name) => [...rust.match(new RegExp(`const ${name}: [^=]*= \\[([^\\]]*)\\]`))[1].matchAll(/"(\w+)"/g)].map((m) => m[1]);
const page = (more = {}) => ({ ...blank("2026-12-22"), waiting: [], ...more });

test("the page and the engine know the same topics, and start with the same ones", () => {
  const own = TOPICS.filter((t) => t.own).map((t) => t.id);
  assert.deepEqual([...rust.matchAll(/Topic \{ id: "(\w+)"/g)].map((m) => m[1]), own);
  assert.deepEqual(TOPICS.filter((t) => !t.own).map((t) => t.id).sort(), list("PARTS").sort());
  assert.deepEqual(FIRST, list("FIRST"));
  assert.equal(new Set(TOPICS.map((t) => t.name)).size, TOPICS.length);
});

test("each topic has an icon", () => {
  const src = readFileSync(new URL("../src/lib/updates/Topics.svelte", import.meta.url), "utf8"), map = Object.fromEntries([...src.match(/ICON[^{]*\{([^}]*)\}/)[1].matchAll(/(\w+): "([^"]+)"/g)].map((m) => [m[1], m[2]]));
  for (const t of TOPICS) assert.ok(DRAWN[map[t.id] ?? `/updates#${t.id}`], t.id);
});

test("the setting is read without fear, and a press turns one on at the end or off", () => {
  assert.deepEqual([topicsOf(undefined), topicsOf(["f1", "f1", 3, "gone", "ai"]), topicsOf([])], [FIRST, ["f1", "ai"], []]);
  assert.deepEqual([flip(["ai", "f1"], "music"), flip(["ai", "f1"], "ai")], [["ai", "f1", "music"], ["f1"]]);
  assert.deepEqual(offOf(TOPICS.map((t) => t.id).filter((id) => id !== "space" && id !== "ai")), ["ai", "space"]);
  assert.deepEqual([shortList([]), shortList(["ai"]), shortList(["ai", "f1"]), shortList(["ai", "f1", "news", "anime"]), shortList(FIRST)], ["Nothing is on", "AI", "AI and Formula 1", "AI, Formula 1, News and Anime", "News, AI, Big games and sales and 4 more"]);
});

test("a held chip goes to the place under the pointer, line after line", () => {
  const at = [[0, 0], [110, 0], [220, 0], [0, 50], [110, 50]].map(([left, top]) => ({ left, top, width: 100, height: 40 }));
  assert.deepEqual([slotOf(at, 10, 20), slotOf(at, 170, 20), slotOf(at, 400, 20), slotOf(at, 5, 70), slotOf(at, 300, 70), slotOf(at, 5, 300), slotOf([], 5, 5)], [0, 2, 3, 3, 5, 5, 0]);
});

test("a topic that is on and was never asked for makes the page not done, one that is off never", () => {
  const day = "2026-12-22", old = page(), made = page({ made: ["one", "world", "brazil", "uk", "ai", "anime"] });
  assert.deepEqual(partsOf(["news", "ai"]), ["one", "world", "brazil", "uk", "ai"]);
  assert.deepEqual([lacks(old, FIRST), lacks(made, ["news", "ai", "anime"]), lacks(made, ["f1", "anime"]), lacks(page({ waiting: ["f1"] }), ["f1"])], [["anime", "games"], [], ["f1"], []]);
  assert.deepEqual([notDone(made, null, day, ["news", "ai"]), notDone(made, null, day, ["news", "f1"]), notDone(made, null, day, [])], [false, true, false]);
  assert.deepEqual([blank(day, []).waiting, blank(day, ["news", "out", "f1"]).waiting], [[], ["one", "world", "brazil", "uk", "f1"]]);
});

test("a topic has two stories at most, says when nothing big was there, and is named when it did not come", () => {
  const s = (id) => ({ id, line: id, topic: "", url: "", source: "Sample" });
  const e = trim(page({ topics: [{ id: "anime", stories: [s("a"), s("b"), s("c")] }, { id: "f1", stories: [] }], waiting: ["books"], failed: ["music", "Sample Radio"] }));
  assert.equal(e.topics[0].stories.length, 2);
  assert.deepEqual(["anime", "f1", "books", "music", "space"].map((id) => topicState(e, id, id === "space")), ["full", "quiet", "wait", "", "wait"]);
  assert.deepEqual([quiet("anime"), quiet("f1"), quiet("phones")], ["Nothing big in anime today.", "Nothing big in Formula 1 today.", "Nothing big in phones and PCs today."]);
  assert.match(missing(e), /Music/);
  assert.doesNotMatch(missing(e), /anime|Formula/i);
});
