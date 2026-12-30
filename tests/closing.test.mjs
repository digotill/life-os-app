// The window closes: all that is typed goes to its file first. What reaches no file keeps the window open once.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { registerHooks } from "node:module";

const src = new URL("../src/", import.meta.url);
const KEEP = "export const leaves = () => {}, here = () => globalThis.page, shows = (p) => p?.on ?? true, living = (globalThis.living = { pages: [] });";
const stubs = {
  svelte: "export const tick = async () => {};",
  "$app/navigation": "export const beforeNavigate = () => {}, goto = (to) => { globalThis.went = to; };",
  "$lib/undo.svelte": "export const undo = (globalThis.undo = { problem: '', key: '' }), dismiss = () => { undo.key = ''; };",
  "$lib/idle/away.svelte": "export const close = () => { globalThis.woke = true; };",
  "$lib/shell/keep.svelte": KEEP,
};
const real = { "$lib/shell/typed": "lib/shell/typed.ts", "$lib/mind/autosave": "lib/mind/autosave.ts", "$lib/run": "lib/run.ts", "./typed": "lib/shell/typed.ts", "./loose": "lib/shell/loose.ts" };
registerHooks({ resolve: (s, c, next) => {
  const id = s === "./keep.svelte" ? "$lib/shell/keep.svelte" : s;
  return stubs[id] ? { url: `data:text/javascript,${encodeURIComponent(stubs[id])}`, shortCircuit: true } : next(real[s] ? new URL(real[s], src).href : s, c);
} });

let fields = []; // what is typed in the forms on screen
let used = null; // the field in use
const field = (value, more = {}) => { const f = { value, isConnected: true, closest: () => null, focus() { used = f; }, scrollIntoView() { f.seen = true; }, blur() { if (used === f) used = null; f.left?.(); }, ...more }; typed.add(f); return f; };
globalThis.document = { get activeElement() { return used; }, querySelectorAll: () => fields };
const window = new EventTarget();
globalThis.addEventListener = window.addEventListener.bind(window);
const typing = () => window.dispatchEvent(new Event("input"));

const { typed } = await import("../src/lib/shell/typed.ts");
const { autosave, hold } = await import("../src/lib/mind/autosave.ts");
const { attempt, onSaved, saving } = await import("../src/lib/run.ts");
const { loose, runs } = await import("../src/lib/shell/loose.ts");
const { mayClose, typedAnywhere } = await import("../src/lib/shell/closing.ts");
const later = (v, ms = 10) => new Promise((r) => setTimeout(() => r(v), ms));
const SAYS = /not saved yet.*again/i;

test("with nothing typed the window closes at once, without a word", async () => {
  assert.equal(await mayClose(), true);
  assert.equal(undo.problem, "");
});

test("words typed just before are in their file before the answer", async () => {
  let file = "";
  const s = autosave(async () => { await later(); file = "typed"; }, 60_000);
  s.queue();
  assert.equal(await mayClose(), true);
  assert.equal(file, "typed");
  await s.done();
});

test("a field that saves when it is left saves too, and every write under way is waited for", async () => {
  const files = [];
  used = field("Oat milk", { left: () => attempt(async () => { await later(); files.push("name"); }, () => {}, () => {}) });
  saving(later().then(() => saving(later().then(() => files.push("tick, and the one behind it")))));
  assert.equal(await mayClose(), true);
  assert.deepEqual(files.sort(), ["name", "tick, and the one behind it"]);
});

test("a half edit on a page that waits is saved as well: there is no way back to it", async () => {
  let done = 0;
  globalThis.page = { on: false };
  const end = hold(async () => { done++; });
  globalThis.page = undefined;
  assert.equal(typedAnywhere(), true, "no fresh start over it either (calendar/zone.ts)");
  assert.equal(await mayClose(), true);
  assert.equal(done, 1);
  end();
});

test("words that reach no file keep the window open once, and the next press closes it", async () => {
  let works = false, tries = 0;
  const end = hold(async () => { tries++; if (!works) throw new Error("The file is locked"); });
  used = field("half a name");
  const mine = used;
  undo.key = "bin"; // the bar of a delete would hide the line
  assert.equal(await mayClose(), false);
  assert.match(undo.problem, SAYS);
  assert.deepEqual([undo.key, used === mine, globalThis.woke], ["", true, true], "the line shows, and the hand goes on in the same field");
  undo.problem = "";
  assert.equal(await mayClose(), true, "he pressed again");
  assert.deepEqual([undo.problem, tries], ["", 2], "said once, and tried once more");
  typing();
  assert.equal(await mayClose(), false, "new words are new");
  typing();
  works = true;
  assert.equal(await mayClose(), true);
  end();
  used = null;
});

test("a failed tick is said too, and two presses at once ask once", async () => {
  typing();
  attempt(() => Promise.reject("The file is locked"), () => {}, () => {});
  const both = [mayClose(), mayClose()];
  assert.equal(both[0], both[1]);
  assert.equal(await both[0], false);
  typing();
});

test("words in a form that was not sent are shown before they go", async () => {
  const f = field("Call the bank");
  fields = [f];
  assert.equal(typedAnywhere(), true);
  assert.equal(await mayClose(), false);
  assert.deepEqual([used, f.seen], [f, true], "it has the caret, and it is on the screen");
  fields = []; used = null;
  typing();
  living.pages = [{ id: "/photos/[[view=albums]]", on: false, holds: () => true }];
  assert.equal(await mayClose(), false);
  assert.equal(globalThis.went, "/photos", "its page comes to the front");
  living.pages = [];
  typing();
  let line = "Buy stamps";
  loose.add(() => line);
  assert.equal(await mayClose(), false, "a line that lives in memory alone");
  line = " ";
  typing();
  assert.deepEqual([typedAnywhere(), await mayClose()], [false, true]);
});

test("every way out of the window asks the page first", () => {
  const read = (f) => fs.readFileSync(new URL(f, import.meta.url), "utf8"), lib = read("../src-tauri/src/lib.rs"), closing = read("../src-tauri/src/closing.rs");
  assert.match(lib, /CloseRequested \{ api, \.\. \} => \{ api\.prevent_close\(\); closing::ask\(w\.app_handle\(\)\) \}/);
  assert.match(lib, /closing::watch\(&w\);/, "Windows signs out");
  assert.match(lib, /fn quit_all[\s\S]{0,200}if !closing::close_windows\(\) \{ return; \}/, "Quit near the clock");
  assert.match(closing, /WM_QUERYENDSESSION if !may_end\(h\)/);
  assert.match(read("../src/routes/+layout.svelte"), /win\.listen<number>\("closing", async \(\{ payload: turn \}\) => \{ const go = await mayClose\(\); if \(go\) await letGo\(\); invoke\("window_closing", \{ turn, go \}\); \}\)/);
});

test("a program in the terminal of Jarvis keeps the window open once, by its name", async () => {
  let name = "Claude Code";
  const it = () => name;
  runs.add(it);
  undo.problem = "";
  assert.equal(await mayClose(), false);
  assert.match(undo.problem, /Claude Code still runs.*again/);
  assert.equal(await mayClose(), true, "the second press ends it");
  name = "";
  assert.equal(await mayClose(), true, "nothing runs");
  runs.delete(it);
});

test("a write that reached its file is told, one that failed is not", async () => {
  let n = 0;
  const off = onSaved(() => n++);
  await saving(Promise.resolve()); await attempt(async () => {}, () => {}, () => {}); await new Promise((r) => setTimeout(r));
  assert.equal(n, 2);
  await saving(Promise.reject(new Error("held"))).catch(() => {}); await saving(Promise.resolve(false)); await new Promise((r) => setTimeout(r));
  assert.equal(n, 2);
  off(); await saving(Promise.resolve()); await new Promise((r) => setTimeout(r));
  assert.equal(n, 2);
});
