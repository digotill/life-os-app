// The films of PC > Cat are made ahead. They must show the cat as it is drawn now, and there must be one for each move, toy and animal.
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { drawn, OUT } from "../scripts/cat/drawn.mjs";

const rust = (f) => readFileSync(new URL(`../src-tauri/src/pet/${f}.rs`, import.meta.url), "utf8");
const ids = (text, from) => [...text.slice(text.indexOf(from)).split("];")[0].matchAll(/^\s*\("(\w+)"|(?<=\[|, )\("(\w+)"/gm)].map((m) => m[1] ?? m[2]);

test("the films show the cat as it is drawn now", () => {
  const made = JSON.parse(readFileSync(join(OUT, "made.json"), "utf8"));
  assert.equal(made.drawn, drawn(), "the cat is drawn in another way now. Run: node scripts/cat/make.mjs");
  const animals = [...rust("body").matchAll(/Coat \{ id: "(\w+)"/g)].map((m) => `hello-${m[1]}`);
  const want = [...ids(rust("life"), "pub const MOVES"), ...ids(rust("toys"), "pub const NAMES"), ...animals].sort();
  assert.ok(animals.length === 12 && want.length > 35);
  assert.deepEqual(made.films, want);
  for (const f of want) assert.ok(existsSync(join(OUT, `${f}.webm`)), f);
});
