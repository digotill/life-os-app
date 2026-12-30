// What runs on its own while nobody touches the page: it must come to an end, and what is read comes before what is drawn.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { costOf, tooMuch } from "../scripts/e2e/cost-logic.mjs";
const read = (f) => readFileSync(new URL(`../src/${f}`, import.meta.url), "utf8").replace(/\r\n/g, "\n");

test("the entrance ends without a page change too, and then no bar keeps its animation", () => {
  assert.match(read("routes/+layout.svelte"), /startOpening\(\);\n\s*comeIn\(\);/);
  assert.match(read("lib/shell/opens.svelte.ts"), /export function comeIn[\s\S]*dataset\.nav = ""/);
  assert.match(read("app.css"), /html\[data-nav\] \[style\*="scaleX\("\] \{ animation: none; \}/);
});

test("nothing in the app moves for ever by CSS", () => {
  assert.doesNotMatch(read("app.css") + read("lib/look/look.css"), /animation:[^;]*\binfinite\b/);
});

test("the cards of a wall share one ear, so a scroll lays the wall out once", () => {
  const tile = read("lib/mind/Tile.svelte");
  assert.equal(tile.match(/new ResizeObserver/g).length, 1);
  assert.ok(tile.indexOf("new ResizeObserver") < tile.indexOf('<script lang="ts">'), "in the part that all cards share");
});

test("the cost of the app is that of all it started, and of nobody else", () => {
  const p = (id, parent, exe, ms, MB) => ({ id, parent, name: `${id}.exe`, exe, ms, bytes: MB * 1048576 });
  const from = [p(1, 0, "C:\\a\\life-os.exe", 100, 50), p(2, 1, "w", 0, 200), p(3, 2, "w", 0, 100), p(9, 0, "C:\\b\\life-os.exe", 0, 70)];
  const to = from.map((x) => ({ ...x, ms: x.ms + x.id * 10 }));
  const c = costOf({ ms: 1000, from, to, gpu: [{ of: "pid_3_luid_0_engtype_3d", n: 4.25 }, { of: "pid_9_luid_0_engtype_3d", n: 60 }], chip: [{ of: "pid_3_luid", n: 3 * 1048576 }] }, "c:\\A\\life-os.exe");
  assert.deepEqual([c.cpu, c.gpu, c.MB, c.chipMB, c.others], [6, 4.3, 350, 3, { "9.exe": 60 }]);
  assert.equal(costOf({ ms: 1, from, to, gpu: [], chip: [] }, "C:\\c.exe").error, "it does not run");
});

test("a part of the app that asks for too much memory is named", () => {
  const MB = 1048576, p = (id, name, kind, mb) => ({ id, parent: id === 1 ? 0 : 1, name, exe: id === 1 ? "a.exe" : "w", kind, ms: 0, bytes: mb * MB });
  const at = (drawing, page, scan) => { const l = [p(1, "a.exe", "", 900), p(2, "w", "gpu-process", drawing), p(3, "w", "renderer", page), { ...p(4, "life-os-scan.exe", "", scan), parent: 0 }]; return tooMuch(costOf({ ms: 1, from: l, to: l, gpu: [], chip: [] }, "a.exe")); };
  assert.deepEqual(at(300, 299, 60), []);
  assert.deepEqual(at(1553, 299, 1280), ["drawing 1553 MB, 800 at most", "scan 1280 MB, 500 at most"]);
  assert.match(readFileSync(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8"), /BROWSER_ARGS: &str = "[^"]*--force-gpu-mem-discardable-limit-mb=\d+ --force-gpu-mem-available-mb=\d+/, "the limits of the drawing");
});
