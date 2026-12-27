import test from "node:test";
import assert from "node:assert/strict";
import { Steady, keyed, renamed, typed } from "../src/lib/steady.ts";

const rest = (ms = 0) => new Promise((r) => setTimeout(r, ms));
/** A file as plan.rs holds it: a line is only changed when it still reads as the page saw it. */
function disk(...text) {
  const d = { text, slow: 1, fail: "" };
  d.read = async () => { const was = [...d.text]; await rest(d.slow); return was.map((raw, line) => ({ line, raw, text: raw.slice(2), done: raw[0] === "x" })); };
  d.check = (it) => { if (d.text[it.line] !== it.raw) throw "The file changed."; };
  d.add = async (t) => { await rest(d.slow); if (d.fail === t) throw "The disk is full."; d.text.push(`o ${t}`); };
  d.done = async (it) => { await rest(d.slow); d.check(it); d.text[it.line] = `x ${it.text}`; };
  d.drop = async (it) => { await rest(d.slow); d.check(it); d.text.splice(it.line, 1); };
  return d;
}
function page(d) {
  const p = { shown: [], problem: "", drawn: 0 };
  p.files = new Steady([], () => d.read(), (x) => { if (x.shown) { p.shown = x.shown; p.drawn++; } if (x.problem !== undefined) p.problem = x.problem; });
  p.find = (key) => keyed(() => "f", p.files.now).find((x) => x.key === key).it;
  return p;
}

test("ten lines typed as fast as a person can all arrive, in their order", async () => {
  const d = disk(), p = page(d), ten = Array.from({ length: 10 }, (_, i) => `line ${i}`);
  p.files.load();
  await Promise.all(ten.map((t) => p.files.run(() => d.add(t))));
  assert.deepEqual(d.text, ten.map((t) => `o ${t}`));
  assert.deepEqual(p.shown.map((x) => x.text), ten);
  assert.equal(p.problem, "");
});

test("a second press finds its line after the first one moved it", async () => {
  const d = disk("o a", "o b", "o c"), p = page(d);
  await p.files.load();
  const all = [p.files.run(() => d.drop(p.find("f|a|1"))), p.files.run(() => d.done(p.find("f|b|1"))), p.files.run(() => d.done(p.find("f|c|1")))];
  assert.deepEqual(await Promise.all(all), [true, true, true]);
  assert.deepEqual(d.text, ["x b", "x c"]);
});

test("the page is not drawn back while a change is on its way", async () => {
  const d = disk("o a", "o b"), p = page(d);
  await p.files.load();
  const n = p.drawn;
  const old = p.files.load(); // a read that began before the change
  const first = p.files.run(() => d.done(p.find("f|a|1"))), second = p.files.run(() => d.done(p.find("f|b|1")));
  await old; await first;
  assert.equal(p.drawn, n, "the second change is not in the file yet");
  await second;
  assert.deepEqual(p.shown.map((x) => x.done), [true, true]);
});

test("one that fails in the middle says why, and the others still arrive", async () => {
  const d = disk(), p = page(d);
  d.fail = "two";
  await p.files.load();
  assert.deepEqual(await Promise.all(["one", "two", "three"].map((t) => p.files.run(() => d.add(t)))), [true, false, true]);
  assert.deepEqual(p.shown.map((x) => x.text), ["one", "three"]);
  assert.match(p.problem, /disk is full/);
  await p.files.refresh();
  assert.equal(p.problem, "", "gone when the window comes back");
});

test("a list reads again before its change when another list wrote since", async () => {
  const d = disk("o a", "o b"), one = page(d), two = page(d);
  await Promise.all([one.files.load(), two.files.load()]);
  one.files.run(() => d.drop(one.find("f|a|1")));
  assert.equal(await two.files.run(() => d.done(two.find("f|b|1"))), true);
  assert.deepEqual(d.text, ["x b"]);
});

test("a line keeps its name when others go, when it is ticked, and when its words change", () => {
  const it = (text) => ({ text }), home = () => "f", names = (l) => keyed(home, l).map((x) => x.key);
  assert.deepEqual(names([it("a"), it("a"), it("b")]), ["f|a|1", "f|a|2", "f|b|1"]);
  const next = it("new words"), list = [it("old"), next];
  renamed(home, list, next, "f|b|1");
  assert.deepEqual(names(list), ["f|old|1", "f|b|1"]);
  assert.equal(new Set(names([next, it("b"), it("b")])).size, 3, "a new line with the old words gets another name");
});

test("a typed line reads as the file gives it back", () => {
  assert.deepEqual(typed("  buy   milk ", ""), { text: "buy milk", date: null });
  assert.deepEqual(typed("buy milk (2026-12-28)", ""), { text: "buy milk", date: "2026-12-28" });
  assert.deepEqual(typed("buy milk (2026-12-28)", "2026-12-30"), { text: "buy milk (2026-12-28)", date: "2026-12-30" });
});
