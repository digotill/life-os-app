// Typed text that did not reach its file: tried again on the next press, and the page cannot be left with it.
import test from "node:test";
import assert from "node:assert/strict";
import { registerHooks } from "node:module";

// The three imports that need the app are small stand-ins here.
const stubs = { "$lib/shell/typed": "export const selfSaving = new WeakSet();", "$app/navigation": "export const beforeNavigate = (f) => { globalThis.leave = f; };", "$lib/undo.svelte": "export const undo = (globalThis.undo = { problem: '' });", "$lib/shell/keep.svelte": "export const leaves = (f) => { globalThis.hide = f; }, here = () => globalThis.page, shows = (p) => p?.on ?? true;" };
registerHooks({ resolve: (s, c, next) => (stubs[s] ? { url: `data:text/javascript,${encodeURIComponent(stubs[s])}`, shortCircuit: true } : next(s, c)) });
const { autosave, hold, openEdit, saveAll } = await import("../src/lib/mind/autosave.ts");

const nav = (to, more = {}) => { const n = { from: { route: { id: "/notes" } }, to: { route: { id: to } }, willUnload: false, stopped: false, cancel() { this.stopped = true; }, ...more }; leave(n); return n.stopped; };

test("a failed save keeps the page and is tried again", async () => {
  let works = false, tries = 0;
  const s = autosave(async () => { tries++; return works ? undefined : false; }, 5);
  assert.equal(await s.flush(), undefined, "nothing typed, nothing to save");
  assert.equal(nav("/money"), false);
  s.queue();
  assert.equal(await s.flush(), false);
  assert.equal(nav("/money"), true, "the page stays");
  assert.equal(undo.problem, "Not saved yet");
  assert.equal(nav("/notes"), false, "another address of the same page is no leaving");
  assert.equal(nav("/money", { willUnload: true }), false, "closing the window is never held up");
  works = true;
  assert.equal(await s.flush(), undefined, "tried again with no new typing");
  assert.ok(tries >= 3);
  assert.equal(nav("/money"), false);
  await s.done();
});

test("a page that waits behind another one saves at once and holds nobody up", async () => {
  let works = false;
  const s = autosave(async () => (works ? undefined : false), 5);
  s.queue();
  const back = hide(); // left with a save that waits
  await s.flush();
  assert.equal(nav("/money"), false, "the next page can be left");
  back();
  assert.equal(nav("/money"), true, "here again, the page stays until its text is saved");
  works = true;
  await s.done();
});

test("a half edit on a page that is left waits there; a text that saves itself is saved from anywhere", async () => {
  const mine = (globalThis.page = { on: true });
  let rows = 0, texts = 0;
  const shut = hold(async () => { rows++; return false; }); // a row whose save fails
  assert.equal(await saveAll(), false, "on the page that shows it is saved, and its failure keeps the page");
  const s = autosave(async () => { texts++; }, 5000);
  mine.on = false;
  s.queue();
  assert.equal(await saveAll(), true, "it holds up nobody, not the new day at midnight either");
  assert.deepEqual([rows, texts], [1, 1]);
  assert.equal(openEdit((p) => p === mine), true, "the frame knows that it waits");
  mine.on = true;
  assert.equal(await saveAll(), false, "back on its page it counts again");
  shut();
  assert.deepEqual([await saveAll(), openEdit((p) => p === mine), rows], [true, false, 2]);
  globalThis.page = undefined;
  await s.done();
});

test("dropped text is never saved", async () => {
  let tries = 0;
  const s = autosave(async () => { tries++; return false; }, 5);
  s.queue();
  await s.flush();
  s.drop();
  assert.notEqual(await s.flush(), false);
  s.queue(); // typed again, and dropped before its save
  s.drop();
  await new Promise((r) => setTimeout(r, 20));
  assert.equal(tries, 1);
  assert.equal(nav("/money"), false);
  await s.done();
});

test("a save that breaks counts as failed, and a page that goes tries again until it works", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  let works = false, tries = 0;
  const s = autosave(async () => { tries++; if (!works) throw new Error("no answer"); }, 5);
  s.queue();
  assert.equal(await saveAll(), false);
  undo.problem = "";
  await s.done();
  assert.equal(undo.problem, "Not saved yet. Trying again.");
  assert.equal(await saveAll(), false, "a restart still waits for it");
  works = true;
  const was = tries;
  t.mock.timers.tick(2000);
  for (let i = 0; i < 9; i++) await Promise.resolve();
  assert.ok(tries > was, "tried again by itself");
  assert.equal(await saveAll(), true);
});

test("typing without a pause is saved every few seconds", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout", "Date"] });
  let tries = 0;
  const s = autosave(async () => { tries++; }, 700, 5000);
  for (let i = 0; i < 60; i++) { s.queue(); t.mock.timers.tick(200); await Promise.resolve(); await Promise.resolve(); } // 12 s, a letter every 200 ms
  assert.equal(tries, 2);
  await s.done();
  assert.equal(tries, 3);
});
