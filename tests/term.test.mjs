// The terminal on the Jarvis page: its keys, the order of what is typed, and that nothing else in the app can reach it.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { codeFolders, inOrder, keyDoes, short } from "../src/lib/term/term-logic.ts";

const src = new URL("../src/", import.meta.url);
const key = (key, more = {}) => ({ type: "keydown", key, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, ...more });

test("Ctrl+C stops the program, and copies only when something is picked", () => {
  assert.equal(keyDoes(key("c", { ctrlKey: true }), false), "own");
  assert.equal(keyDoes(key("c", { ctrlKey: true }), true), "copy");
  assert.equal(keyDoes(key("C", { ctrlKey: true, shiftKey: true }), false), "copy");
  assert.equal(keyDoes(key("v", { ctrlKey: true }), false), "paste");
  assert.equal(keyDoes(key("v", { altKey: true }), false), "own", "Claude Code pastes a picture with it");
  assert.equal(keyDoes(key("Enter", { shiftKey: true }), false), "line");
  assert.equal(keyDoes(key("F6"), false), "out");
  for (const k of ["Enter", "Escape", "Tab", "c", "v"]) assert.equal(keyDoes(key(k), true), "own", k);
});

test("no folder under 01_Personal is offered", () => {
  assert.deepEqual(codeFolders(["C:\\code", "C:\\x\\01_Personal\\code", "D:/01_personal", "C:\\my 01_Personal"]), ["C:\\code", "C:\\my 01_Personal"]);
  assert.equal(short("D:\\Work\\web pages\\"), "web pages");
});

test("letters go out one after the other, and none is lost", async () => {
  const sent = [], free = [];
  const type = inOrder((t) => { sent.push(t); return new Promise((r) => free.push(r)); });
  type("a"); type("b"); type("c");
  assert.deepEqual(sent, ["a"]);
  free.shift()();
  await new Promise(setImmediate);
  assert.deepEqual(sent, ["a", "bc"]);
});

test("only the terminal's own file calls its commands, and only Jarvis takes it in", () => {
  const files = fs.readdirSync(src, { recursive: true }).map((f) => f.replaceAll("\\", "/")).filter((f) => /\.(ts|svelte)$/.test(f) && !f.startsWith("lib/dev/"));
  const read = (f) => fs.readFileSync(new URL(f, src), "utf8");
  assert.deepEqual(files.filter((f) => /term_(open|write|size|end|apps)/.test(read(f))), ["lib/term/term.svelte.ts"]);
  assert.deepEqual(files.filter((f) => /["'](\$lib\/term\/|\.\/)(term\.svelte|View\.svelte)["']/.test(read(f))).sort(), ["lib/term/View.svelte", "routes/jarvis/+page.svelte"]);
  // A paired phone may call only what this list names.
  assert.ok(!/term_\w+\(/.test(fs.readFileSync(new URL("../src-tauri/src/link/table.rs", import.meta.url), "utf8")));
});
