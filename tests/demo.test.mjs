// The demo of the website (scripts/demo.mjs): its files are found in any folder, and a fresh start goes back to its own page.
import assert from "node:assert/strict";
import fs from "node:fs";
import { test } from "node:test";
import { page, relative } from "../scripts/demo.mjs";

test("addresses stand beside the page, and links of the app stay", () => {
  assert.equal(relative('`/wall/${id}.webp` url("/grain.png") goto("/calendar/week")'), '`./wall/${id}.webp` url("./grain.png") goto("/calendar/week")');
  for (const f of fs.readdirSync("static", { withFileTypes: true })) if (f.isDirectory() && f.name !== "phone") assert.equal(relative(`"/${f.name}/x"`), `"./${f.name}/x"`, `the demo does not find static/${f.name}`);
  assert.equal(relative('load("/gym")'), 'load("./gym")');
  assert.equal(relative('a("/wall/x")\n<style>b { background: url("/grain.png") }</style>'), 'a("./wall/x")\n<style>b { background: url("/grain.png") }</style>');
  assert.equal(relative('location.reload(); location.replace("/");'), "globalThis.__again(); globalThis.__again();");
  const html = page('<head>\n<link rel="icon" href="/favicon.png" />\n<script>import("/_app/a.js")</script></head>');
  assert.ok(html.includes('href="./favicon.png"') && html.includes('import("./_app/a.js")') && html.indexOf("replaceState") < html.indexOf("favicon"));
});

test("no page starts itself again in a way the demo does not know", () => {
  const all = fs.readdirSync("src", { recursive: true }).filter((f) => /\.(ts|svelte)$/.test(f) && !/lib.(link|dev)./.test(f)).map((f) => [f, relative(fs.readFileSync(`src/${f}`, "utf8"))]);
  assert.deepEqual(all.filter(([, t]) => /\blocation\.(reload|replace|assign|href ?=[^=])/.test(t)).map(([f]) => f), []);
});
