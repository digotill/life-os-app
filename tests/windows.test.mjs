// Every file that draws a window, a menu or a large view stands on the list of scripts/e2e/windows.mjs, so none is forgotten when the
// windows are opened in a half and in the smallest window (node scripts/e2e/hits.mjs <port> --windows).
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { WINDOWS } from "../scripts/e2e/windows.mjs";

/** Not opened there, and why. */
const LEFT_OUT = { "shell/More": "only on a phone, which never has two pages" };
const files = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? files(d + "/" + e.name) : e.name.endsWith(".svelte") ? [d + "/" + e.name] : []));
const root = new URL("../src", import.meta.url).pathname.replace(/^\/(?=\w:)/, "");
const nameOf = (f) => f.slice(root.length + 1).replace(/\.svelte$/, "").replace(/^lib\//, "").replace(/^routes\//, "../routes/");

test("every window is on the list", () => {
  const listed = new Set(WINDOWS.map(([, file]) => file));
  const drawn = files(root).filter((f) => /\brole=("|\{[^}]*")(dialog|alertdialog|menu|listbox)"|class="scrim"/.test(fs.readFileSync(f, "utf8"))).map(nameOf);
  assert.ok(drawn.length > 25, "the search finds nothing any more");
  assert.deepEqual(drawn.filter((f) => !listed.has(f) && !(f in LEFT_OUT)), []);
});

test("the list names files that are there, each window once", () => {
  assert.deepEqual(WINDOWS.map(([, file]) => file).filter((f) => !fs.existsSync(`${root}/${f.startsWith("../") ? f.slice(3) : "lib/" + f}.svelte`)), []);
  const names = WINDOWS.map(([name]) => name);
  assert.equal(new Set(names).size, names.length);
});
