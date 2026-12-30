// `npm run dev` has an answer for every command the app asks, so no page is empty there by mistake. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const read = (f) => fs.readFileSync(new URL(`../src/${f}`, import.meta.url), "utf8");

test("the mock answers every command the pages ask", () => {
  const files = fs.readdirSync(new URL("../src", import.meta.url), { recursive: true }).map((f) => f.replaceAll("\\", "/")).filter((f) => /\.(ts|svelte)$/.test(f) && !f.startsWith("lib/dev/"));
  const asked = new Set(files.flatMap((f) => [...read(f).matchAll(/invoke(?:<[^(]*>)?\(\s*["']([a-z_]+)["']/g)].map((m) => m[1])));
  assert.ok(asked.size > 180, `only ${asked.size} commands found`);
  const mock = read("lib/dev/mock.ts"), engine = mock.slice(mock.indexOf("const handlers")) + read("lib/dev/shopping.ts") + read("lib/dev/make.ts") + read("lib/dev/own-mock.ts") // spread into it
    + read("lib/dev/mock-discover.ts")
    + read("lib/dev/mock-recipes.ts")
    ;
  assert.deepEqual([...asked].filter((c) => !new RegExp(`(^|[\\s,{])${c}: `, "m").test(engine)), []);
});
