import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { fit, MODELS, modelOf, MORES, more, pictureIn, span, tooOld } from "../src/lib/mind/more-logic.ts";

const read = (f) => fs.readFileSync(new URL(`../${f}`, import.meta.url), "utf8").replaceAll("\r\n", "\n");
const rust = read("src-tauri/src/jarvis_more.rs"), live = rust.slice(0, rust.indexOf("#[cfg(test)]"));

test("each of the five has a switch that is off at first, and the app knows it everywhere", () => {
  const prefs = read("src/lib/prefs.svelte.ts"), merge = read("src-tauri/src/settings.rs"), phone = read("src-tauri/src/link/routes.rs");
  assert.equal(MORES.length, 5);
  for (const { pref, name, goes } of MORES) {
    const key = pref.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);
    assert.ok(prefs.includes(`${pref}: s.${key} === true`), `${pref} is on without a yes`);
    assert.ok(prefs.includes(`${pref}: "${key}"`) && live.includes(`"${key}"`) && merge.includes(`"${key}"`), key);
    assert.ok(!phone.includes(key), `a phone can say yes to ${key}`);
    assert.ok(name && /go(es)? to Claude/.test(goes), `${pref} does not say what leaves`);
  }
});

test("a card in the chat says the same as Settings", () => {
  for (const pref of ["jarvisCalendar", "jarvisMemory"]) assert.ok(live.includes(`goes: "${more(pref).goes}"`), pref);
});

test("only four files of Life OS are read for what leaves, and nothing is written but the small list", () => {
  assert.deepEqual([...new Set([...live.matchAll(/join\(("[a-z.-]+"|LIST)\)/g)].map((m) => m[1]))].sort(), ['"focus.md"', '"people.md"', '"today"', '"todo.md"', "LIST"].sort()); // people.md: only to keep its names off the list
  assert.deepEqual([...live.matchAll(/write_atomic\(&?(\w+),/g)].map((m) => m[1]), ["p", "p", "p"]);
  assert.doesNotMatch(live, /calendar_create|calendar_update|plan_item|healthbook|\bmoney::|\bmind::|private_list/);
});

test("the two buttons ask with no tools at all", () => {
  assert.equal(live.match(/claude::words\(Ask::new\(/g).length, 1);
  assert.doesNotMatch(live, /\.tools\(|\.talk\(|web_search/);
});

test("a plan that stood too long is made again", () => {
  const puts = [{ s: 600 }, { s: 700 }];
  assert.equal(tooOld(puts, "2026-12-22", "2026-12-22", 595), false);
  assert.equal(tooOld(puts, "2026-12-22", "2026-12-22", 608), false);
  assert.equal(tooOld(puts, "2026-12-22", "2026-12-22", 611), true);
  assert.equal(tooOld(puts, "2026-12-22", "2026-12-23", 10), true);
  assert.equal(span({ s: 545, e: 600 }), "09:05 to 10:00");
});

test("a picture gets smaller, never larger, and words win over it", () => {
  assert.deepEqual(fit(3136, 1000), { w: 1568, h: 500 });
  assert.deepEqual(fit(10, 9000), { w: 2, h: 1568 });
  assert.deepEqual(fit(1, 90000), { w: 1, h: 1568 });
  assert.deepEqual(fit(300, 200), { w: 300, h: 200 });
  const png = { type: "image/png" };
  assert.equal(pictureIn([{ type: "text/html" }, png], ["Files"]), png);
  assert.equal(pictureIn([png], ["text/plain", "Files"]), undefined);
  assert.equal(pictureIn([], ["Files"]), undefined);
});

test("the model is chosen by its name, and the old switch Quick is the small one", () => {
  assert.equal(modelOf({}), "opus");
  assert.equal(modelOf({ jarvis_quick: true }), "haiku");
  assert.equal(modelOf({ jarvis_quick: true, jarvis_model: "opus" }), "opus", "the new choice wins");
  assert.equal(modelOf({ jarvis_model: "gone" }), "opus");
  const claude = read("src-tauri/src/claude/mod.rs"), allowed = /"jarvis_model" => .*?\[(.*?)\]/.exec(read("src-tauri/src/settings.rs"))[1];
  assert.deepEqual(allowed.match(/\w+/g), MODELS.map((m) => m.id));
  for (const { id, name } of MODELS) assert.ok(claude.includes(`"claude-${name.toLowerCase().replace(/[ .]/g, "-")}"`) && (id === "opus" || claude.includes(`"${id}" => Kind::`)), name);
});
