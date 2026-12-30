// Settings: the search, the palettes that left the list, and the last file of Capture. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { choices, ids, label, PALETTES } from "../src/lib/palettes.ts";
import { samePath } from "../src/lib/pc/capture-logic.ts";

const read = (f) => readFileSync(new URL(`../src/${f}`, import.meta.url), "utf8");

test("a palette that left the list stays for whoever has it, and nobody else gets it", () => {
  const ten = PALETTES.map((p) => p.id);
  assert.equal(ten.length, 10);
  assert.deepEqual(choices("cream").map((p) => p.id), ten);
  assert.deepEqual(choices("olive", "clay", "olive").map((p) => p.id), [...ten, "clay", "olive"]);
  assert.equal(label("indigo"), "Indigo");
});

test("each palette, also one that left, has its colours, and app.html knows the same ids", () => {
  const css = read("app.css"), html = read("app.html");
  for (const id of ids) assert.ok(css.includes(`[data-palette="${id}"]`) || id === "cream", id);
  const [, now, left] = /var now = "([a-z ]+)", ok = now \+ " ([a-z ]+)"/.exec(html);
  assert.deepEqual([now.split(" "), left.split(" ")], [PALETTES.map((p) => p.id), ids.slice(PALETTES.length)]);
});

/** The pages with settings, each with the files its rows are in. */
const PLACES = {
  "/settings": ["routes/settings/+page.svelte", "lib/settings/Backup.svelte", "lib/settings/HomeFolder.svelte", "lib/settings/Health.svelte", "lib/life/WhereRow.svelte"],
  "/pc/settings": ["lib/settings/PcParts.svelte", "lib/settings/Capture.svelte", "lib/settings/Dictation.svelte", "lib/settings/Dictionary.svelte", "lib/settings/PillSays.svelte", "lib/settings/OnTop.svelte"],
  "/jarvis/settings": ["routes/jarvis/settings/+page.svelte", "lib/settings/ClaudeKey.svelte", "lib/settings/MakeFolders.svelte"],
};

test("every link to a part of Settings leads to one", () => {
  const ids = Object.fromEntries(Object.entries(PLACES).map(([p, files]) => [p, new Set([...files.map(read).join("").matchAll(/\bid="s-(\w+)"/g)].map((m) => m[1]))]));
  assert.ok(["app", "data", "about", "dict"].every((id) => ids["/settings"].has(id)) && ids["/pc/settings"].has("words") && ["key", "make", "remembers"].every((id) => ids["/jarvis/settings"].has(id)));
  for (const f of readdirSync(new URL("../src", import.meta.url), { recursive: true }).map((f) => f.replaceAll("\\", "/")).filter((f) => /\.(svelte|ts)$/.test(f) && f !== "lib/moved.ts"))
    for (const [, page, id] of read(f).matchAll(/["'`]((?:\/pc|\/jarvis)?\/settings)#s-(\w+)/g)) assert.ok(ids[page].has(id), `${f}: ${page} ${id}`);
});

test("each switch of settings.json stands in one place", () => {
  const seen = {};
  for (const f of readdirSync(new URL("../src", import.meta.url), { recursive: true }).map((f) => f.replaceAll("\\", "/")).filter((f) => f.endsWith(".svelte")))
    for (const [row] of read(f).matchAll(/<Switch\b[^\n]*/g)) for (const [, key] of row.matchAll(/\bon=\{!?prefs\.(\w+)\}/g)) (seen[key] ??= []).push(f);
  assert.ok(seen.claude && seen.jarvis && seen.jarvisMemory && seen.sounds, Object.keys(seen).join());
  assert.deepEqual(Object.entries(seen).filter(([, at]) => at.length > 1), []);
  assert.deepEqual([seen.claude, seen.jarvis, seen.live, seen.slash].flat(), Array(4).fill("lib/settings/Dictation.svelte"));
  for (const part of ["OnTop", "Dictation", "Dictionary", "ClaudeKey", "MakeFolders", "Remembers", "WhereRow"]) {
    const at = readdirSync(new URL("../src", import.meta.url), { recursive: true }).filter((f) => f.endsWith(".svelte") && new RegExp(`<${part}\\b`).test(read(f.replaceAll("\\", "/"))));
    assert.equal(at.length, 1, `${part}: ${at}`);
  }
});

test("the last file is found, whichever way its path is written", () => {
  assert.ok(samePath("C:\\Users\\you/Clips\\A b.mp4", "c:/Users/you/Clips/A b.mp4"));
  assert.ok(!samePath("C:/Clips/a.mp4", "C:/Clips/b.mp4"));
});

test("dictation has one switch, and its words stand only in its own file", () => {
  const rust = readFileSync(new URL("../src-tauri/src/dictation/mod.rs", import.meta.url), "utf8"), page = read("routes/settings/+page.svelte");
  assert.match(rust, /pub const ON: bool = (true|false);/);
  assert.match(read("lib/settings/PcParts.svelte"), /\{#if info\?\.dictation\}\s+<section class="card" id="s-talk">/);
  for (const f of ["lib/settings/PillSays.svelte", "lib/settings/ClaudeKey.svelte"]) assert.doesNotMatch(read(f), /dictat|Alt( \+ |<\/kbd>)/, f);
});

test("the phone has one switch for the pages and one for Rust, both the same, and while they are off nothing starts", () => {
  const rust = (f) => readFileSync(new URL(`../src-tauri/src/${f}`, import.meta.url), "utf8"), of = (t, re) => re.exec(t)?.[1];
  const page = of(read("lib/link/on.ts"), /PHONE: boolean = (true|false);/), link = rust("link/mod.rs");
  assert.ok(page && page === of(link, /pub const ON: bool = (true|false);/));
  assert.match(link, /pub fn start\(app: tauri::AppHandle\) \{\s+if !on\(\) \{ return; \}/);
  assert.match(rust("phone.rs"), /pub fn start\(\) \{\s+if !crate::link::ON \{ return; \}/);
  if (page === "false") assert.doesNotMatch(read("routes/settings/+page.svelte").replace(/\{#if PHONE\}.*|<script[\s\S]*<\/script>/g, "").replace(/onPhone/g, ""), /phone inbox|pair/i);
});

test("the clipboard shelf is gone, and only its old files are still named, to take them away", () => {
  const all = [["src", /\.(ts|svelte)$/], ["src-tauri/src", /\.rs$/]].flatMap(([d, re]) => readdirSync(new URL(`../${d}`, import.meta.url), { recursive: true }).filter((f) => re.test(f)).map((f) => [f.replaceAll("\\", "/"), readFileSync(new URL(`../${d}/${f}`, import.meta.url), "utf8")]));
  assert.deepEqual(all.filter(([, t]) => /clip_shelf|clipboard_(list|copy|remove|empty)|AddClipboardFormatListener|Clipboard shelf/.test(t)).map(([f]) => f), []);
  assert.deepEqual(all.filter(([, t]) => /LifeOSDesktop\\clipboard/.test(t)).map(([f]) => f), ["pc/mod.rs"]);
});
