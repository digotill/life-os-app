// docs/source-layer.md names every key that settings.rs takes, and no other. A key that is lost in a join shows here.
import assert from "node:assert/strict";
import fs from "node:fs";
import test from "node:test";

const read = (p) => fs.readFileSync(new URL(`../${p}`, import.meta.url), "utf8");

test("the list of settings keys is the allowlist", () => {
  const rust = read("src-tauri/src/settings.rs").split("fn merge(")[1].split("_ => return Err(")[0];
  const takes = [...rust.matchAll(/^ {8}((?:"[a-z_]+"(?: \| )?)+) =>/gm)].flatMap((m) => m[1].match(/[a-z_]+/g)).sort();
  const names = read("docs/source-layer.md").split("## Settings keys")[1].split("\nGone since")[0].split("\n").filter((l) => l.startsWith("| `")).flatMap((l) => l.split("|")[1].match(/[a-z_]+/g)).sort();
  assert.equal(takes.length, 95);
  assert.deepEqual(names, takes);
});
