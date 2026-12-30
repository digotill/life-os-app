// Every box that scrolls has the app's bar in its place (class `scrolls`), or none (`nobar`). One without both puts it against the words.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const src = new URL("../src/", import.meta.url);
const files = fs.readdirSync(src, { recursive: true }).map(String).filter((f) => f.endsWith(".svelte")).map((f) => f.replaceAll("\\", "/"));
// A reason for each: a lens on a picture, a page of the reader, a grid that only a very low window scrolls, a small menu, a sheet on the phone.
const OWN = {
  "lib/media/Strip.svelte": "strip", "lib/documents/Sheet.svelte": "paper", "lib/calendar/MonthGrid.svelte": "weeks", "lib/projects/TaskPop.svelte": "pop",
  "lib/calendar/EventPopover.svelte": "pop", "lib/Unsaved.svelte": "words", "lib/wellbeing/Cook.svelte": "timers",
};

test("a box that scrolls has a place for its bar", () => {
  const bad = [];
  for (const f of files) {
    const text = fs.readFileSync(new URL(f, src), "utf8"), css = text.slice(text.lastIndexOf("<style")).replace(/\/\*[^]*?\*\//g, ""), html = text.slice(0, text.lastIndexOf("<style"));
    const given = files.map((g) => fs.readFileSync(new URL(g, src), "utf8")).filter((t) => t.includes(`${f.split("/").at(-1)}"`)); // a ":global" box stands in the pages that use this part
    for (const [, sel, body] of css.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
      if (!/overflow(-y)?:[^;]*\b(auto|scroll)\b/.test(body) || /overflow: auto hidden/.test(body)) continue;
      const name = sel.trim().split(",")[0].match(/([.\w-]+)\)?$/)?.[1] ?? "";
      if (OWN[f] === name.replace(".", "")) continue;
      const tag = name.startsWith(".") ? new RegExp(`class="[^"]*\\b${name.slice(1)}\\b[^"]*"`, "g") : new RegExp(`<${name}\\b[^>]*>`, "g");
      const ok = (h) => [...h.matchAll(tag)].some(([t]) => /\bscrolls\b|\bnobar\b/.test(t));
      if (!ok(html) && !(sel.includes(":global(") && given.length && given.every(ok))) bad.push(`${f}: ${sel.trim()}`);
    }
  }
  assert.deepEqual(bad, []);
});
