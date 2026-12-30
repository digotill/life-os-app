// Which pages wait behind the one that shows (src/lib/shell/keep-logic.ts), and what they hear and save meanwhile.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { registerHooks } from "node:module";
import { isOf, turnTo } from "../src/lib/shell/keep-logic.ts";

// The two files with runes run as they are: a rune is a plain function here, and what they import from the app is a small stand-in.
const APP = "export const untrack = (f) => f(), dropTip = () => {}, afterSwap = async () => {}, moving = () => !!globalThis.moves, whenStill = (f) => void (globalThis.moves ? globalThis.moves.push(f) : f()), here = () => globalThis.asks, ymd = () => '', sameOr = (_, x) => x; export class Steady { constructor(...a) { this.tell = a[2]; } load = async () => {}; refresh = async () => { globalThis.heard++; }; } export const editItem = 0, removeItem = 0, setDone = 0, setTreat = 0, ready = 0, noteDone = 0, noteMove = 0, loose = new Set(), typed = 0, typedDay = 0;";
registerHooks({ resolve: (s, c, next) => (s === "./keep-logic" ? next(s + ".ts", c) : /^(svelte|\$lib\/.*|\.\/here)$/.test(s) ? { url: `data:text/javascript,${encodeURIComponent(APP)}`, shortCircuit: true } : next(s, c)) });
const ends = [];
globalThis.$state = Object.assign((v) => v, { raw: (v) => v });
globalThis.$derived = (v) => v;
globalThis.$effect = (f) => ends.push(f());
globalThis.document = new EventTarget();
globalThis.window = Object.assign(new EventTarget(), { setInterval, clearInterval, ResizeObserver: class {} });
const { gate, Kept } = await import("../src/lib/shell/keep.svelte.ts");
const { keepFresh, Lists } = await import("../src/lib/lists.svelte.ts");
gate();
const focus = () => { globalThis.heard = 0; window.dispatchEvent(new Event("focus")); return globalThis.heard; };
/** Runs `f` as a part of this page does. */
const as = (page, f) => { globalThis.asks = page; try { return f(); } finally { globalThis.asks = undefined; } };

const walk = (ids, { most = 2, shut = () => false, words = () => false } = {}, pages = []) => {
  for (const id of ids) pages = turnTo(pages, id, () => ({ id, seen: 0 }), { most, shut, words });
  return pages;
};
const ids = (pages) => pages.map((p) => p.id);

test("a page that is opened again is the same one, in its place", () => {
  const a = walk(["/media", "/notes"]), b = turnTo(a, "/media", () => assert.fail("made again"), { most: 2, shut: () => false, words: () => false });
  assert.equal(b, a, "the same list, so nothing in the window is moved");
});
test("the one looked at longest ago goes first", () => {
  assert.deepEqual(ids(walk(["/a", "/b", "/c", "/d"])), ["/b", "/c", "/d"]);
  assert.deepEqual(ids(walk(["/a", "/b", "/c", "/a", "/d"])), ["/a", "/c", "/d"], "a was looked at again");
});
test("a page with typed words goes last, but the number holds", () => {
  const words = (p) => p.id === "/a";
  assert.deepEqual(ids(walk(["/a", "/b", "/c", "/d"], { words })), ["/a", "/c", "/d"]);
  assert.equal(walk(["/a", "/b", "/c", "/d", "/e"], { words: () => true }).length, 3);
});
test("pages that listen with one function each lose only their own", () => {
  const a = new Kept("/a"), b = new Kept("/b"), both = () => globalThis.heard++;
  for (const p of [a, b]) as(p, () => window.addEventListener("focus", both));
  a.on = false;
  assert.equal(focus(), 1, "only the page that shows hears it");
  window.removeEventListener("focus", both); // an effect of the page that shows ends: no page is known then
  assert.deepEqual([a.ears.size, b.ears.size], [1, 0]);
  as(b, () => window.addEventListener("focus", both));
  a.gone = true;
  window.removeEventListener("focus", both); // the page that waited is dropped
  assert.deepEqual([a.ears.size, b.ears.size, focus()], [0, 1, 1]);
  a.gone = false;
  as(a, () => window.addEventListener("focus", both));
  as(a, () => window.removeEventListener("focus", both)); // the page itself asks, while another one shows
  assert.deepEqual([a.ears.size, b.ears.size, focus()], [0, 1, 1]);
  window.removeEventListener("focus", both);
  assert.equal(focus(), 0);
});
test("a list that several pages show is read again for the one that is left over", () => {
  const list = new (class extends Lists { read = async () => []; })([]), a = new Kept("/a"), b = new Kept("/b");
  ends.length = 0;
  for (const p of [b, a]) as(p, () => keepFresh(list));
  a.on = false;
  ends[1](); // the page that waits ends its own, whatever the window knows of it
  assert.deepEqual([a.ears.size, b.ears.size, focus()], [0, 1, 1]);
  ends[0]();
  assert.equal(focus(), 0);
});
test("what a page does at its end it does when it is left too: its end can come hours later", () => {
  const src = new URL("../src/", import.meta.url), read = (f) => fs.readFileSync(new URL(f, src), "utf8");
  const FINE = {
    "lib/calendar/BirthdayCard.svelte": "the words stay in the open card",
    "lib/calendar/EventPopover.svelte": "the words stay in the open card",
    "lib/calendar/Periods.svelte": "the words stay in the open card",
    "lib/ListEditor.svelte": "the line stays in its box, and is added when the box goes",
    "lib/discover/One.svelte": "only a timer",
    "lib/life/ProblemBox.svelte": "autosave saves when the page is left",
    "lib/media/ForYou.svelte": "only a timer",
    "lib/discover/FreeNow.svelte": "only a timer",
    "lib/mind/EveningPage.svelte": "it lies over all pages and belongs to none",
    "lib/mind/keep.svelte.ts": "autosave saves when the page is left",
    "lib/mind/NotesHead.svelte": "only the words of the search",
    "lib/projects/Task.svelte": "the open row comes back with the page, and its words wait in the list when it does not",
    "lib/TaskRow.svelte": "as Task.svelte",
    "lib/updates/Feeds.svelte": "the address stays in the open window",
    "lib/remember.ts": "a page that waits still has its state",
    "routes/plan/dump/+page.svelte": "a page that waits still takes the words it hears",
    "routes/plan/+page.svelte": "what is open comes back with the page",
  };
  const ends = fs.readdirSync(src, { recursive: true }).map((f) => String(f).replaceAll("\\", "/")).filter((f) => /\.(ts|svelte)$/.test(f) && /\bonDestroy\(/.test(read(f)));
  assert.deepEqual(ends.filter((f) => !/\bleaves\(/.test(read(f))).sort(), Object.keys(FINE).sort());
  assert.match(read("routes/notes/lists/+page.svelte"), /leaves\(\(\) => void saveLeft\(\)\);\s+onDestroy\(saveLeft\);/);
});
test("leaving runs what the page asked for, once, and its answer on the way back", () => {
  const page = new Kept("/notes/lists"), did = [];
  page.leaves(() => { did.push("saved"); return () => did.push("back"); });
  page.leaves(() => void did.push("saved too")); // a save gives no way back
  page.hide(); page.hide();
  assert.deepEqual(did, ["saved", "saved too"]);
  page.show({ append() {} });
  assert.deepEqual(did, ["saved", "saved too", "back"]);
});
test("a page behind the PIN is gone as soon as it is left", () => {
  const shut = (p) => p.id === "/photos/albums/documents";
  assert.deepEqual(ids(walk(["/photos/albums/documents"], { shut })), ["/photos/albums/documents"]);
  assert.deepEqual(ids(walk(["/photos/albums/documents", "/notes"], { shut })), ["/notes"]);
});
test("a press on a name that leads to another page closes nothing here", () => {
  assert.deepEqual(["/photos", "/photos/albums", "/money"].map((p) => isOf("/photos/[[view=albums]]", p)), [true, true, false]);
  assert.deepEqual(["/calendar/day", "/calendar"].map((p) => isOf("/calendar/[view=view]", p)), [true, false]);
  assert.deepEqual([isOf("/", "/"), isOf("/", "/plan"), isOf("/plan", "/plan/focus")], [true, false, false]);
  const page = new Kept("/calendar/[view=view]"), press = (on) => {
    globalThis.heard = 0;
    window.dispatchEvent(Object.defineProperty(new Event("pointerdown"), "target", { value: { closest: () => on && { pathname: on } } }));
    return globalThis.heard;
  };
  as(page, () => window.addEventListener("pointerdown", () => globalThis.heard++));
  assert.deepEqual([press("/money"), press("/calendar/week"), press()], [0, 1, 1]);
  page.gone = true;
});

test("a timer of a page waits while a page moves, and comes once after it", async () => {
  const page = new Kept("/a", false), wait = (ms) => new Promise((r) => setTimeout(r, ms));
  let n = 0;
  const id = as(page, () => window.setInterval(() => n++, 5));
  await wait(30);
  assert.ok(n > 0, "it runs while nothing moves");
  globalThis.moves = [];
  const was = n;
  await wait(40);
  assert.equal(n, was, "not during a move");
  assert.equal(globalThis.moves.length, 1, "one tick waits, not each of them");
  const [late] = globalThis.moves;
  globalThis.moves = undefined;
  late();
  assert.equal(n, was + 1);
  window.clearInterval(id);
  late();
  assert.equal(n, was + 1, "a timer that was ended does not come any more");
});
