// What goes to the crash log of the laptop: each error once, never a flood, never on a phone.
import test from "node:test";
import assert from "node:assert/strict";

const sent = [], on = {};
globalThis.window = { __TAURI_INTERNALS__: { invoke: async (cmd, args) => { sent.push([cmd, args]); throw new Error("no answer"); } } };
globalThis.addEventListener = (kind, f) => { on[kind] = f; };
const { wordsOf, tellError, watchErrors, atPage, caught } = await import("../src/lib/crash.ts");

test("an error says its kind, its words and its first place", () => {
  const e = new TypeError("x is not a function");
  e.stack = "TypeError: x is not a function\n    at go (http://tauri.localhost/_app/a.js:12:34)\n    at http://tauri.localhost/_app/b.js:1:2";
  assert.deepEqual(wordsOf(e), { what: "TypeError: x is not a function", at: "a.js:12:34" });
  assert.deepEqual(wordsOf("Could not save"), { what: "Could not save", at: "" });
  for (const odd of [null, undefined, 0, {}, Object.create(null)]) assert.ok(wordsOf(odd).what);
  assert.equal(wordsOf("a".repeat(9000)).what.length, 1000);
});

test("nothing is sent before the window listens, then each error once and 20 at most", () => {
  atPage("/plan"); caught(new Error("early"));
  assert.equal(sent.length, 0, "a phone never listens");
  watchErrors();
  atPage("/plan"); atPage(null);
  assert.deepEqual(sent.splice(0), [["page_here", { page: "/plan" }]]);
  on.error({ message: "ResizeObserver loop limit exceeded" });
  for (let n = 0; n < 3; n++) on.error({ message: "Oops", filename: "a.js", lineno: 1, colno: 2 });
  assert.deepEqual(sent.splice(0), [["page_error", { what: "Oops", at: "a.js:1:2" }]]);
  for (let n = 0; n < 50; n++) on.unhandledrejection({ reason: `Bad ${n}` });
  assert.equal(sent.length, 19);
  tellError({ get message() { throw new Error("odd"); } });
});
