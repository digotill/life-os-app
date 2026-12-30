import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const calls = [];
let answer = async (cmd) => cmd;
globalThis.window = { __TAURI_INTERNALS__: { invoke: (cmd, args) => { calls.push([cmd, args]); return answer(cmd); } } };
const { AHEAD, ask, forgetAhead, readAhead } = await import("../src/lib/ahead.ts");
const count = (cmd) => calls.filter(([c]) => c === cmd).length;

test("an answer asked for ahead is taken once, and a new one is read after that", async () => {
  readAhead("/notes"); readAhead("/notes");
  assert.equal(count("notes_list"), 1, "asked once");
  assert.equal(await ask("notes_list"), "notes_list");
  assert.equal(count("notes_list"), 1);
  await ask("notes_list");
  assert.equal(count("notes_list"), 2);
});

test("a press elsewhere, a failed read and other words give a new answer", async () => {
  readAhead("/notes/lists"); forgetAhead();
  await ask("life_lists");
  assert.equal(count("life_lists"), 2);
  answer = async () => { throw "no file"; };
  readAhead("/travel");
  await new Promise((r) => setTimeout(r, 0));
  answer = async (cmd) => cmd;
  assert.equal(await ask("life_trips"), "life_trips");
  readAhead("/journal");
  await ask("journal_list", {});
  assert.equal(count("journal_list"), 2, "the whole list is another question than the last weeks");
});

test("a page without files to read ahead asks nothing, and only pages that exist are named", async () => {
  const n = calls.length;
  for (const p of ["/photos/albums/documents", "/photos/private", "/updates", "/calendar/week"]) readAhead(p);
  assert.equal(calls.length, n);
  for (const p of Object.keys(AHEAD)) assert.ok(fs.existsSync(new URL(`../src/routes${p}/+page.svelte`, import.meta.url)), p);
});

test("each command that is read ahead only reads, and its page takes the answer", () => {
  const src = new URL("../src/", import.meta.url), code = fs.readdirSync(src, { recursive: true }).map(String).filter((f) => /\.(ts|svelte)$/.test(f) && !/ahead\.ts$/.test(f)).map((f) => fs.readFileSync(new URL(f.replaceAll("\\", "/"), src), "utf8")).join("\n");
  const cmds = [...new Set(Object.values(AHEAD).flatMap((f) => f().map(([c]) => c)))];
  for (const c of cmds) assert.match(code, new RegExp(`\\bask(<[^(]*>)?\\("${c}"`), c);
  const rust = new URL("../src-tauri/src/", import.meta.url), all = fs.readdirSync(rust, { recursive: true }).map(String).filter((f) => f.endsWith(".rs")).map((f) => fs.readFileSync(new URL(f.replaceAll("\\", "/"), rust), "utf8").replaceAll("\r\n", "\n")).join("\n");
  for (const c of cmds) {
    const body = all.split(`pub fn ${c}(`)[1]?.split("\n}\n")[0].split("\n#[")[0];
    assert.ok(body, c);
    assert.doesNotMatch(body, /saving\(\)|write_atomic|Command::new|spawn/, c);
  }
});
