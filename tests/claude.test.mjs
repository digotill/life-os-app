import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { BAD_KEY, calm, NO_KEY, money, needsKey, SPENT, total } from "../src/lib/claude.ts";

const rust = fs.readFileSync(new URL("../src-tauri/src/claude/mod.rs", import.meta.url), "utf8");

test("the page knows the three calm lines, word for word", () => {
  for (const [name, line] of Object.entries({ NO_KEY, BAD_KEY, SPENT })) assert.ok(rust.includes(`${name}: &str = "${line}"`), name);
  assert.ok(needsKey(NO_KEY) && needsKey(`Error: ${BAD_KEY}`));
  assert.ok(!needsKey("") && !needsKey(SPENT));
  assert.ok(calm(SPENT) && calm(NO_KEY) && !calm("") && !calm("Claude took too long. Try again."));
});

test("a small sum is not nothing", () => {
  assert.equal(money(4.374), "about $4.37");
  assert.equal(money(0.004), "under $0.01");
  assert.equal(money(0), "about $0.00");
  assert.equal(total([{ name: "a", asks: 1, tokens: 1, dollars: 1.5 }, { name: "b", asks: 1, tokens: 1, dollars: 0.25 }]), 1.75);
});
