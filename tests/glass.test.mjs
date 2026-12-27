// The surfaces follow the five rules of the Glass section in app.css: what opens over the page is a `.float`, and writes no
// ground, shadow or blur of its own.
import { test } from "node:test";
import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";

const files = globSync("src/**/*.svelte").map((f) => [f.replaceAll("\\", "/"), readFileSync(f, "utf8")]);

test("only Glass blurs", () => {
  const own = files.flatMap(([f, t]) => [...t.matchAll(/backdrop-filter: ([^;]+);/g)].filter((m) => !["none", "var(--glass-blur)"].includes(m[1])).map((m) => `${f}: ${m[1]}`));
  assert.deepEqual(own, []);
  // A live blur is for what opens over the page and for the row of sub-tabs, not for what always stands or scrolls.
  assert.deepEqual(files.filter(([, t]) => t.includes("backdrop-filter: var(--glass-blur)")).map(([f]) => f), ["src/lib/ui/PageTabs.svelte"]);
});

test("a part that floats writes no ground, edge, shadow or blur of its own", () => {
  const bad = [];
  for (const [f, t] of files) {
    const names = new Set([...t.matchAll(/class="([^"{]*\bfloat\b[^"{]*)"/g)].flatMap((m) => m[1].split(/\s+/)).filter((n) => n && !["float", "card", "btn", "nobar", "tip"].includes(n)));
    for (const n of names)
      for (const m of t.matchAll(new RegExp(`\\n {2,4}\\.${n} \\{([^}]*)\\}`, "g")))
        if (/(^|[\s;])(background|box-shadow|backdrop-filter|border):/.test(m[1])) bad.push(`${f} .${n}`);
  }
  assert.deepEqual([...new Set(bad)], []);
});

test("what lies behind a window has one ground", () => {
  const own = files.filter(([, t]) => /\.(scrim|layer) \{[^}]*background/.test(t)).map(([f]) => f);
  assert.deepEqual(own, []);
});

test("a text field takes the ground of .field", () => {
  const own = files.flatMap(([f, t]) => [...t.matchAll(/^[^{\n]*\b(?:input|textarea)\b[^{\n]*\{[^}]*background: var\(--(?:card|card-2|hover|soft)\)/gm)].map(() => f));
  assert.deepEqual(own, []);
});
