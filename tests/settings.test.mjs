// Settings: the search, the palettes that left the list, and the last file of Capture. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { hit, wordsOf } from "../src/lib/settings/find.ts";
import { choices, ids, label, PALETTES, poolOf } from "../src/lib/palettes.ts";
import { samePath } from "../src/lib/pc/capture-logic.ts";

const read = (f) => readFileSync(new URL(`../src/${f}`, import.meta.url), "utf8");

test("a row stays when it or the names above it have every word", () => {
  const row = " Capture Clip Press the key after a good moment";
  assert.deepEqual(wordsOf("  Clip  KEY "), ["clip", "key"]);
  assert.ok(hit(wordsOf("KEY capt"), row));
  assert.ok(!hit(wordsOf("key colour"), row));
  assert.deepEqual(wordsOf("   "), []); // then there is no search
});

test("a palette that left the list stays for whoever has it, and nobody else gets it", () => {
  const ten = PALETTES.map((p) => p.id);
  assert.equal(ten.length, 10);
  assert.deepEqual(choices("cream").map((p) => p.id), ten);
  assert.deepEqual(choices("olive", "clay", "olive").map((p) => p.id), [...ten, "clay", "olive"]);
  assert.equal(label("indigo"), "Indigo");
  assert.deepEqual([poolOf(""), poolOf("clay,rose"), poolOf("clay,plum,honey,none")], [ten, ten, ["honey", "plum"]]);
});

test("each palette, also one that left, has its colours, and app.html knows the same ids", () => {
  const css = read("app.css"), html = read("app.html");
  for (const id of ids) assert.ok(css.includes(`[data-palette="${id}"]`) || id === "cream", id);
  const [, now, left] = /var now = "([a-z ]+)", ok = now \+ " ([a-z ]+)"/.exec(html);
  assert.deepEqual([now.split(" "), left.split(" ")], [PALETTES.map((p) => p.id), ids.slice(PALETTES.length)]);
});

test("every link to a part of Settings leads to one", () => {
  const page = read("routes/settings/+page.svelte"), parts = new Set([...page.matchAll(/<Part id="(\w+)"/g)].map((m) => m[1]));
  for (const f of readdirSync(new URL("../src", import.meta.url), { recursive: true }).map((f) => f.replaceAll("\\", "/")).filter((f) => /\.(svelte|ts)$/.test(f) && f !== "lib/moved.ts"))
    for (const [, id] of read(f).matchAll(/\/settings#s-(\w+)/g)) assert.ok(parts.has(id) || (f === "lib/moved.ts" && ["jarvis", "key", "make", "shopping"].includes(id)), `${f}: ${id}`);
  // What went to the page of Jarvis: its rows have the names that the links use.
  const rows = ["lib/mind/Setup.svelte", "lib/settings/ClaudeKey.svelte", "lib/settings/MakeFolders.svelte"].map(read).join("");
  for (const f of ["lib/moved.ts", "lib/ui/KeyLink.svelte", "lib/shopping/Said.svelte", "lib/make/OpenIn.svelte"]) {
    const ids = [...read(f).matchAll(/\/jarvis#s-(\w+)/g)].map((m) => m[1]);
    assert.ok(ids.length && ids.every((id) => rows.includes(`id="s-${id}"`)), `${f}: ${ids}`);
  }
});

test("the last file is found, whichever way its path is written", () => {
  assert.ok(samePath("C:\\Users\\you/Clips\\A b.mp4", "c:/Users/you/Clips/A b.mp4"));
  assert.ok(!samePath("C:/Clips/a.mp4", "C:/Clips/b.mp4"));
});

test("dictation has one switch, and its words stand only in its own file", () => {
  const rust = readFileSync(new URL("../src-tauri/src/dictation/mod.rs", import.meta.url), "utf8"), page = read("routes/settings/+page.svelte");
  assert.match(rust, /pub const ON: bool = (true|false);/);
  assert.match(read("lib/settings/PcParts.svelte"), /\{#if info\?\.dictation\}\s*<Part id="talk"/);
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
