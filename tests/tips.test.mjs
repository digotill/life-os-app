// Tooltips: only the exact value of a mark (`use:tip`) and a name that is cut (`cutNames` in viz/tip.ts). A `title` brings up the box of the browser.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { parse } from "svelte/compiler";

const SRC = new URL("../src/", import.meta.url);
const TITLES = []; // the file of an element that may have a `title`: none
const MARKS = [ // the files with a chart, a day or a bead that says its value
  "lib/calendar/YearView.svelte", "lib/gym/Bars.svelte", "lib/media/History.svelte", "lib/money/Curve.svelte", "lib/overview/More.svelte", "lib/pc/BlockMap.svelte",
  "lib/updates/Chart.svelte", "lib/viz/Columns.svelte", "lib/viz/Meter.svelte", "lib/viz/MiniBars.svelte", "lib/viz/Ring.svelte", "lib/viz/Strip.svelte",
  "routes/fitness/+page.svelte", "routes/overview/habits/+page.svelte", "routes/pc/storage/+page.svelte", "routes/plan/focus/Week.svelte", "routes/plan/travel/+page.svelte",
];

test("no element has a title, and only a mark has a tip", () => {
  const bad = [];
  for (const raw of readdirSync(SRC, { recursive: true })) {
    const file = raw.replaceAll("\\", "/");
    if (!file.endsWith(".svelte")) continue;
    const text = readFileSync(new URL(file, SRC), "utf8"), at = (n) => `${file}:${text.slice(0, n.start).split("\n").length}`;
    const walk = (n) => {
      if (!n || typeof n !== "object") return;
      if (Array.isArray(n)) return n.forEach(walk);
      if (n.type === "RegularElement" || n.type === "SvelteElement") {
        if (n.name === "title" && !TITLES.includes(file)) bad.push(`${at(n)} an SVG title`);
        for (const a of n.attributes) {
          if (a.type === "Attribute" && a.name === "title" && !TITLES.includes(file)) bad.push(`${at(a)} title`);
          if (a.type === "UseDirective" && a.name === "tip" && !MARKS.includes(file)) bad.push(`${at(a)} use:tip`);
        }
      }
      for (const k in n) if (k !== "parent") walk(n[k]);
    };
    walk(parse(text, { modern: true }).fragment);
  }
  assert.deepEqual(bad, []);
});
