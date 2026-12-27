// Make: the door of the locked frame, the bridge to the commands, and what the page works out by itself.
// The wall itself is tried in a real engine, in make-wall.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import { registerHooks } from "node:module";
import path from "node:path";
import vm from "node:vm";
import { best, flood, MOST, POINTS, RATE, says, size, word } from "../src/lib/make/door.ts";
import { after, before, cameOf, doing, giveBack, inTurn, lastUsed, newer, way } from "../src/lib/make/make-logic.ts";

const read = (f) => fs.readFileSync(new URL("../" + f, import.meta.url), "utf8");
const under = (dir) => fs.readdirSync(new URL("../" + dir, import.meta.url), { recursive: true }).map((f) => `${dir}/${f.replaceAll("\\", "/")}`);

test("the door takes these forms and nothing else", () => {
  const good = [
    { tool: "ready" }, { tool: "pong", n: 3 }, { tool: "keep", id: 1, text: "" }, { tool: "kept", id: 2 }, { tool: "wrong", text: "x", line: 0 },
  ];
  for (const g of good) assert.deepEqual(word(structuredClone(g)), g);
  assert.deepEqual(word({ tool: "look", step: "pressing", other: true }), { tool: "step", step: "pressing", other: true });
  assert.deepEqual(word({ tool: "look", done: true, points: [{ id: "opens", n: 0, says: "I am safe" }], bad: ["x"] }), { tool: "looked", points: [{ id: "opens", n: 0 }], bad: ["x"] });
  const bad = [
    null, undefined, "ready", 1, [], [{ tool: "ready" }], new Map([["tool", "ready"]]), new Date(), {}, { tool: "invoke", cmd: "settings_get" }, { tool: "ready", more: 1 },
    { tool: "keep", id: 1 }, { tool: "keep", id: 1, text: { toString: () => "x" } }, { tool: "keep", id: 1, text: new Uint8Array(4) }, { tool: "keep", id: "1", text: "x" }, { tool: "keep", id: 1, text: "x", name: "another tool" },
    { tool: "keep", id: -1, text: "x" }, { tool: "keep", id: 1.5, text: "x" }, { tool: "kept", id: 1, name: "../x" }, { tool: "pong", n: NaN }, { tool: "wrong", text: "x".repeat(301), line: 1 },
    { tool: "look", done: true, points: [{ id: "I looked at everything", n: 1 }], bad: [] }, { tool: "look", done: true, points: Array(99).fill({ id: "opens", n: 1 }), bad: [] }, { tool: "look", done: true, points: [], bad: [1] },
    { tool: "look", step: 5 }, Object.create({ tool: "ready" }), Object.assign(Object.create(null), { tool: "ready" }),
  ];
  for (const b of bad) assert.equal(word(b), null, JSON.stringify(b));
});

test("one megabyte, counted in bytes, and the same in Rust", () => {
  assert.equal(size("é"), 2);
  assert.equal(size("x".repeat(MOST)), MOST);
  assert.ok(size("é".repeat(MOST / 2 + 1)) > MOST && size("x".repeat(MOST + 5)) > MOST);
  assert.equal(MOST, 1024 * 1024);
  assert.match(read("src-tauri/src/make/files.rs"), /pub const KEEPS: usize = 1024 \* 1024;/);
  let t = 0;
  const much = flood(() => t);
  for (let i = 0; i < RATE; i++) assert.equal(much(), false);
  assert.equal(much(), true);
  t = 1000;
  assert.equal(much(), false, "a new second starts anew");
});

test("two to four points, in our words, and none that was not looked at", () => {
  const all = POINTS.map((id) => ({ id, n: 3 }));
  assert.deepEqual(best([...all].reverse()).map((p) => p.id), POINTS.slice(0, 4));
  assert.deepEqual(best([{ id: "fits", n: 0 }, { id: "fits", n: 0 }]).length, 1);
  assert.deepEqual(best([]), []);
  for (const p of all) assert.match(says(p), /^[A-Z0-9].{8,60}\.$/);
  assert.equal(says({ id: "press", n: 1 }), "Its button was pressed and gave no error.");
});

test("the frame of a tool has one sandbox, made in one place", () => {
  const made = under("src").filter((f) => /\.(ts|svelte|html)$/.test(f)).filter((f) => /allow-(scripts|same-origin|popups|forms|downloads|modals|top-navigation)/.test(read(f)));
  assert.deepEqual(made, ["src/lib/make/frame.ts"]);
  assert.deepEqual(read(made[0]).match(/allow-[a-z-]+/g), ["allow-scripts"]);
  assert.match(read("src-tauri/src/make/frame/outer.html"), /<iframe sandbox="allow-scripts" /);
  const rules = JSON.parse(read("src-tauri/src/make/frame/rules.json"));
  assert.equal(rules.tool, "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data: blob:; font-src data:; media-src data: blob:; connect-src 'none'; form-action 'none'; base-uri 'none'; frame-src 'none'");
  assert.match(rules.outer, /^default-src 'none';.*; frame-src 'self'; sandbox allow-scripts$/);
});

test("the instruction names the colours that a tool gets, and the two letters", () => {
  const rust = read("src-tauri/src/make/write.rs"), rules = rust.slice(rust.indexOf('RULES: &str = r#"'), rust.indexOf('"#;'));
  const theme = read("src/lib/make/theme.ts"), map = theme.slice(theme.indexOf("COLOURS = {"), theme.indexOf("} as const"));
  const ours = [...map.matchAll(/"?([a-z-]+)"?: "--/g)].map((m) => m[1]).concat("font", "serif").sort();
  assert.deepEqual([...new Set([...rules.matchAll(/--([a-z-]+)/g)].map((m) => m[1]))].sort(), ours);
  for (const [, token] of map.matchAll(/: "(--[a-z0-9-]+)"/g)) assert.ok(read("src/app.css").includes(`${token}: `), token);
  assert.doesNotMatch(rules, /[Dd]igo/);
});

// ---- The bridge (frame/bridge.js) ----

/** The scripts of the Tauri that Cargo.lock names, when they are on this computer. */
function tauri() {
  const version = /name = "tauri"\nversion = "([^"]+)"/.exec(read("src-tauri/Cargo.lock").replaceAll("\r", ""))[1];
  const all = path.join(process.env.CARGO_HOME ?? path.join(os.homedir(), ".cargo"), "registry", "src");
  const at = (fs.existsSync(all) ? fs.readdirSync(all) : []).map((d) => path.join(all, d, `tauri-${version}`, "scripts")).find((d) => fs.existsSync(d));
  return { version, at };
}
const BRIDGE = read("src-tauri/src/make/frame/bridge.js");

test("the bridge is Tauri's own, but for its first lines", (t) => {
  const { version, at } = tauri();
  assert.ok(BRIDGE.includes(`Tauri ${version},`), `Tauri is ${version} now: hold bridge.js against its scripts/ipc-protocol.js and name that version`);
  if (!at) return t.skip("the source of Tauri is not on this computer");
  const code = (s) => s.replace(/^\s*\/\/.*$/gm, "").replace(/\s+/g, " ").trim();
  const from = (s, mark) => s.slice(s.indexOf(mark));
  const theirs = fs.readFileSync(path.join(at, "ipc-protocol.js"), "utf8"), made = fs.readFileSync(path.join(at, "process-ipc-message-fn.js"), "utf8");
  assert.equal(code(from(BRIDGE, "function sendIpcMessage")), code(from(theirs, "function sendIpcMessage")));
  assert.ok(code(BRIDGE).includes(`const processIpcMessage = ${code(made)}`));
});

test("only the page itself gets the key", async () => {
  const sent = [];
  const run = (top) => {
    const window = { chrome: { webview: {} }, RTCPeerConnection: 1, webkitRTCPeerConnection: 1, __TAURI_INTERNALS__: { convertFileSrc: (c, p) => `http://${p}.localhost/${c}`, runCallback() {} } };
    window.top = top ? window : {};
    vm.runInNewContext(BRIDGE.replace("__INVOKE_KEY__", '"secret"'), { window, Headers, console, fetch: async (url, o) => { sent.push([url, o.headers.get("Tauri-Invoke-Key"), o.body]); return new Response("1", { headers: { "content-type": "application/json", "Tauri-Response": "ok" } }); } });
    return window;
  };
  const page = run(true);
  page.__TAURI_INTERNALS__.postMessage({ cmd: "x", callback: 1, error: 2, payload: { a: 1 } });
  assert.deepEqual(sent, [["http://ipc.localhost/x", "secret", '{"a":1}']]);
  assert.ok(page.chrome.webview && page.RTCPeerConnection);
  const frame = run(false);
  assert.equal(frame.__TAURI_INTERNALS__.postMessage, undefined);
  assert.deepEqual([frame.chrome.webview, frame.RTCPeerConnection, frame.webkitRTCPeerConnection], [undefined, undefined, undefined]);
});

// ---- What the page works out ----

const v = (n, from, more = {}) => ({ n, from, day: "2026-12-25", wish: `wish ${n}`, said: "", points: [], bad: [], ...more });

test("a step back is the version it was made from, a step forward the newest made from it", () => {
  const t = { name: "A", version: 3, dollars: 0, used: "", versions: [v(1, 0), v(2, 1), v(3, 1), v(4, 3), v(5, 3)] };
  assert.deepEqual(way(t).map((x) => x.n), [1, 3]);
  assert.deepEqual([before(t), after(t)], [1, 5]);
  assert.deepEqual([before({ ...t, version: 1 }), after({ ...t, version: 1 }), after({ ...t, version: 5 })], [0, 3, 0]);
  assert.deepEqual([way({ ...t, versions: [] }), before({ ...t, versions: [] })], [[], 0], "a tool whose about.md was lost");
  assert.deepEqual(way({ ...t, version: 2, versions: [v(2, 2)] }).length, 1, "a file by hand that points at itself does not hang the page");
});

test("what is being done is said in words, and never that it looked before it did", () => {
  const j = (more) => ({ step: "writing", letters: 0, more: 0, ...more });
  assert.equal(doing(j()), "Thinks");
  assert.match(doing(j(), 40), /^Thinks, 40 seconds/);
  assert.equal(doing(j({ letters: 3214 })), "Writes, 3,214 letters");
  assert.equal(doing(j({ letters: 90000, more: 1 })), "It is long. Going on, 90,000 letters");
  assert.equal(doing(j({ step: "looking", letters: 5 })), "Opens it and looks at it");
  assert.equal(doing(j({ step: "repairing", letters: 1 })), "Repairs it, 1 letter");
});

test("events in the wrong order and words that come back", () => {
  const j = (id, step, look = 0) => ({ id, step, look });
  assert.ok(newer(null, j(1, "writing")) && newer(j(1, "done"), j(2, "writing")) && newer(j(1, "looking", 1), j(1, "repairing", 1)));
  assert.ok(!newer(j(2, "writing"), j(1, "done")) && !newer(j(1, "done"), j(1, "looking", 1)) && !newer(j(1, "looking", 2), j(1, "looking", 1)));
  assert.equal(giveBack("a tea timer", ""), "a tea timer");
  assert.equal(giveBack("a tea timer", " a tea timer "), "a tea timer");
  assert.equal(giveBack("a tea timer", "and red"), "a tea timer\nand red");
  assert.deepEqual(["2026-12-25 10:00", "2026-12-24 23:59", "2026-12-01 10:00", "2025-01-02", "", "x"].map((d) => lastUsed(d, "2026-12-25")), ["Today", "Yesterday", "1 Dec", "2 Jan 2025", "", ""]);
});

test("the saves of a tool reach its file one after another, and a read waits for them", async () => {
  let file = "";
  const save = (text, ms, fails) => inTurn("a", () => new Promise((done, no) => setTimeout(() => (fails ? no(new Error("locked")) : done((file = text))), ms)));
  const all = [save("t", 30), save("te", 10, true).catch(() => "told"), save("tea", 1), inTurn("a", async () => file), inTurn("b", async () => file)];
  assert.deepEqual(await Promise.all(all), ["t", "told", "tea", "tea", ""], "another tool does not wait");
});

/** The app's side of a tool (src/lib/make/frame.ts) with a clock of its own. `answers`: the tool gives a sign of life. */
registerHooks({ resolve: (s, c, next) => next(s === "./door" ? "./door.ts" : s, c) });
async function atTool() {
  const { lock } = await import("../src/lib/make/frame.ts");
  const at = { now: 0, answers: true, over: "", quiet: false, said: [], beat: null, late: [], hear: null };
  const was = Object.fromEntries(["window", "document", "performance", "setInterval", "clearInterval", "setTimeout"].map((k) => [k, Object.getOwnPropertyDescriptor(globalThis, k)]));
  const put = (k, value) => Object.defineProperty(globalThis, k, { value, configurable: true, writable: true });
  put("window", { addEventListener: (_, f) => (at.hear = f), removeEventListener() {} });
  put("document", { hidden: false });
  put("performance", { now: () => at.now });
  put("setInterval", (f) => (at.beat = f));
  put("clearInterval", () => {});
  put("setTimeout", (f) => at.late.push(f));
  const inner = { postMessage: (m) => { at.said.push(m); if (m.tool === "ping" && at.answers) at.hear({ source: inner, origin: "null", data: { tool: "pong", n: m.n } }); } };
  const tool = lock({ contentWindow: [inner], remove() {} }, () => ({}), { keep: async () => true, kept: async () => "", over: (why) => (at.over = why), quiet: (yes) => (at.quiet = yes) });
  at.hear({ source: inner, origin: "null", data: { tool: "ready" } });
  return { at, tool, inner, back: () => { for (const [k, d] of Object.entries(was)) d ? Object.defineProperty(globalThis, k, d) : delete globalThis[k]; } };
}
test("a card in the chat finds the tool that came of its words, also after a rename", () => {
  const t = (name, wish, used) => ({ name, used, versions: [{ n: 1, wish }, { n: 2, wish: "larger" }] });
  const tools = [t("Tea", "a tea timer", "2026-12-01 10:00"), t("Other name", "a tea timer", "2026-12-20 10:00"), t("Bill", "split a bill", "2026-12-25 10:00")];
  assert.equal(cameOf(" a tea timer ", tools)?.name, "Other name");
  assert.equal(cameOf("larger", tools), undefined, "a change of a tool built none");
});
test("a tool is not ended because the laptop slept", async () => {
  const { at, back } = await atTool();
  try {
    const beats = (n, ms = 1500) => { for (let i = 0; i < n; i++) { at.now += ms; at.beat(); } };
    beats(4);
    at.answers = false; // awake again, and the tool needs a moment
    beats(1, 3 * 3600_000);
    assert.deepEqual([at.over, at.quiet], ["", false], "the night counts for nothing");
    beats(1); at.answers = true; beats(1);
    assert.deepEqual([at.over, at.quiet], ["", false]);
    at.answers = false;
    beats(5);
    assert.deepEqual([at.over, at.quiet], ["", true], "one that really hangs is still found");
    beats(12);
    assert.equal(at.over, "quiet");
  } finally { back(); }
});
test("the app hears what a tool said last before it goes on", async () => {
  const { at, tool, inner, back } = await atTool();
  try {
    let done = 0;
    at.answers = false;
    const all = tool.heardAll().then(() => done++);
    const { n } = at.said.at(-1);
    at.hear({ source: inner, origin: "null", data: { tool: "pong", n: n - 1 } });
    await Promise.resolve();
    assert.equal(done, 0, "an older sign says nothing about the last word");
    at.hear({ source: inner, origin: "null", data: { tool: "pong", n } });
    await all;
    const hangs = tool.heardAll();
    at.late.at(-1)(); // a tool that does not answer holds nobody up
    await hangs;
  } finally { back(); }
});
