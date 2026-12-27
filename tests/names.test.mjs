// Windows does not see capitals in file names: an import of "./idle.svelte" opens Idle.svelte there, not idle.svelte.ts.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

test("no two files of a folder differ only in capitals", () => {
  const seen = new Map(), twice = [];
  for (const f of fs.readdirSync(new URL("../src/", import.meta.url), { recursive: true })) {
    const key = String(f).toLowerCase().replace(/\.(ts|js)$/, "");
    if (seen.has(key)) twice.push(`${seen.get(key)} and ${f}`);
    seen.set(key, f);
  }
  // A folder may have the name of the file beside it: link.ts and link/.
  assert.deepEqual(twice.filter((t) => t.split(" and ").every((n) => /\.\w+$/.test(n))), []);
});
