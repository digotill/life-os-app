// A text and its file: changed elsewhere, put away, locked, and what a closed window left behind.
import test from "node:test";
import assert from "node:assert/strict";
import { put, take, rescue, keepDraft, draftOf } from "../src/lib/mind/put.ts";
import { merge3 } from "../src/lib/mind/merge.ts";

const box = new Map();
globalThis.localStorage = new Proxy({ getItem: (k) => box.get(k) ?? null, setItem: (k, v) => void box.set(k, String(v)), removeItem: (k) => void box.delete(k) }, { ownKeys: () => [...box.keys()], getOwnPropertyDescriptor: (_, k) => ({ enumerable: true, configurable: true, value: box.get(k) }) });

function disk(files = {}) {
  let clock = 10;
  const d = { files: {}, writes: 0, locked: false, set(id, text) { d.files[id] = { v: { text }, mtime: ++clock }; } };
  for (const [k, v] of Object.entries(files)) d.set(k, v);
  d.kind = {
    name: "note",
    read: async (id) => d.files[id] && structuredClone(d.files[id]),
    write: async (id, v, since) => {
      if (d.locked) throw "Could not save: in use";
      if (id && !d.files[id]) throw "That note is gone. Reload.";
      if (id && d.files[id].mtime > since) throw "Changed on disk. Reload to see it.";
      const at = id || `new ${++d.writes}`;
      d.set(at, v.text);
      return { id: at, mtime: d.files[at].mtime };
    },
    merge: (b, m, t) => { const x = merge3(b.text, m.text, t.text); return { v: { text: x.text }, both: x.both }; },
    clean: (v) => ({ text: v.text.trim() }),
    blank: (v) => !v.text,
  };
  return d;
}
const doc = (d, id) => { const x = { id, key: id || "?1", base: d.files[id]?.v ?? { text: "" }, since: d.files[id]?.mtime ?? 0, v: { ...(d.files[id]?.v ?? { text: "" }) }, get: () => x.v, set: (v) => { x.v = v; } }; return x; };

test("a file changed elsewhere is put together with what was typed", async () => {
  const d = disk({ a: "one\ntwo" }), x = doc(d, "a");
  d.set("a", "one, changed\ntwo");
  x.v = { text: "one\ntwo, typed" };
  assert.equal(await put(d.kind, x), false);
  assert.equal(d.files.a.v.text, "one, changed\ntwo, typed");
  assert.equal(x.v.text, "one, changed\ntwo, typed", "the page shows it too");
  x.v = { text: x.v.text + "!" };
  await put(d.kind, x);
  assert.equal(d.files.a.v.text, "one, changed\ntwo, typed!");
});

test("the same words changed in both: both stay, and it says so", async () => {
  const d = disk({ a: "book" }), x = doc(d, "a");
  d.set("a", "book about trains");
  x.v = { text: "book on sailing" };
  assert.equal(await put(d.kind, x), true);
  assert.equal(d.files.a.v.text, "book about trains\nbook on sailing");
});

test("a save that arrived without its answer does not double the words", async () => {
  const d = disk({ a: "one" }), x = doc(d, "a"), { write } = d.kind;
  d.kind.write = async (...a) => { await write(...a); throw "The laptop is away."; };
  x.v = { text: "one, words o" };
  await assert.rejects(put(d.kind, x));
  d.kind.write = async () => { throw "The laptop is away."; };
  x.v = { text: "one, words one" };
  await assert.rejects(put(d.kind, x));
  x.v = { text: "one, words one two" };
  keepDraft(d.kind, x);
  d.kind.write = write;
  assert.equal(await put(d.kind, x), false);
  assert.equal(d.files.a.v.text, "one, words one two");
  d.set("a", "one, words o"); // the same with the window closed in between
  await rescue(d.kind, () => false);
  assert.equal(d.files.a.v.text, "one, words one two");
});

test("nothing typed takes the file as it is", async () => {
  const d = disk({ a: "one" }), x = doc(d, "a");
  d.set("a", "other");
  x.v = { text: "one " }; // a space at the end is no change, but the next word needs it
  assert.equal(take(d.kind, x, d.files.a), false);
  assert.equal(x.v.text, "other ");
});

test("put away elsewhere while typing: the text becomes a new one", async () => {
  const d = disk({ a: "one" }), x = doc(d, "a");
  delete d.files.a;
  x.v = { text: "one more" };
  await put(d.kind, x);
  assert.equal(d.files[x.id].v.text, "one more");
  const empty = doc(d, "");
  await put(d.kind, empty);
  assert.equal(empty.id, "", "an untouched new one makes no file");
});

test("a locked file fails and changes nothing", async () => {
  const d = disk({ a: "one" }), x = doc(d, "a");
  d.locked = true;
  x.v = { text: "two" };
  await assert.rejects(put(d.kind, x).catch((e) => { throw new Error(e); }), /in use/);
  assert.equal(x.v.text, "two");
});

test("what a closed window left behind is saved by the next one", async () => {
  const d = disk({ a: "one", b: "same" }), x = doc(d, "a"), y = doc(d, "b"), z = doc(d, "");
  x.v = { text: "one typed" };
  z.v = { text: "a new note" };
  for (const k of [x, y, z]) keepDraft(d.kind, k);
  d.set("a", "first\none"); // and it changed while the app was closed
  const was = d.files.b.mtime;
  d.locked = true;
  await rescue(d.kind, () => false);
  assert.ok(draftOf(d.kind, "a"), "still locked: it waits for the next time");
  d.locked = false;
  await rescue(d.kind, (k) => k === "a"); // on a page now: that page has it
  assert.equal(d.files.a.v.text, "first\none");
  await rescue(d.kind, () => false);
  assert.equal(d.files.a.v.text, "first\none typed");
  assert.equal(d.files.b.mtime, was, "the same text is not written again");
  assert.ok(Object.values(d.files).some((f) => f.v.text === "a new note"));
  assert.equal(box.size, 0);
});
