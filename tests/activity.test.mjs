import { test } from "node:test";
import assert from "node:assert/strict";
import { EIGHT, HOLD, LAST, Order, add, at, bars, charge, lasts, loses, offers, path, percent, room, scale, sentence, slide, speeds, stairs, value } from "../src/lib/pc/activity-logic.ts";

const MB = 1 << 20;
const row = (key, mb, more = {}) => ({ key, icon: null, name: key, kind: "app", part: "", tool: false, cpu: 0, mem: mb * MB, disk: 0, gpu: 0, count: 1, end: true, asked: null, ends: 0, ...more });
const keys = (o) => o.rows.map((r) => r.key).join("");

test("a row takes another's place only after three seconds as the larger one", () => {
  const o = new Order(), big = [row("a", 900), row("b", 500)], turned = [row("a", 900), row("b", 1000)];
  assert.equal(keys(o.step(big, "mem", 0)), "ab");
  for (const t of [1000, 2000, 3000]) assert.equal(keys(o.step(turned, "mem", t)), "ab");
  assert.equal(keys(o.step(turned, "mem", 4000)), "ba");
  // One second the other way starts the wait again.
  o.step(big, "mem", 5000); o.step(big, "mem", 6000); o.step(turned, "mem", 7000); o.step(big, "mem", 8000);
  assert.equal(keys(o.step(big, "mem", 10_000)), "ba");
  assert.equal(keys(o.step(big, "mem", 11_000)), "ab");
});

test("a row can pass many at once, and a new one waits at the end", () => {
  const o = new Order(), some = ["a", "b", "c", "d"].map((k, i) => row(k, 900 - i * 100));
  assert.equal(keys(o.step(some, "mem", 0)), "abcd");
  const all = [...some, row("n", 2000)];
  assert.equal(keys(o.step(all, "mem", 1000)), "abcdn");
  assert.equal(keys(o.step(all, "mem", 3900)), "abcdn");
  assert.equal(keys(o.step(all, "mem", 1000 + HOLD)), "nabcd");
});

test("another sort is there at once, and Windows stands apart", () => {
  const o = new Order(), all = [row("a", 900, { cpu: 1 }), row("b", 500, { cpu: 30 }), row("w", 9000, { kind: "windows" })];
  const first = o.step(all, "mem", 0);
  assert.deepEqual([keys(first), first.windows.key], ["ab", "w"]);
  assert.equal(keys(o.step(all, "cpu", 100)), "ba");
  assert.equal(new Order().step(Array.from({ length: 12 }, (_, i) => row(`${i} `, 900 - i)), "mem", 0).rows.length, EIGHT);
});

test("a row that falls under the limit stays three seconds, one that was ended goes at once", () => {
  const o = new Order(), a = row("a", 900), b = row("b", 500);
  o.step([a, b], "mem", 0);
  assert.equal(keys(o.step([a], "mem", 1000)), "ab");
  assert.equal(keys(o.step([a, b], "mem", 3500)), "ab"); // it came back
  assert.equal(keys(o.step([a], "mem", 4000)), "ab");
  assert.equal(keys(o.step([a], "mem", 7000)), "a");
  o.step([a, { ...b, asked: 900 }], "mem", 8000);
  assert.equal(keys(o.step([a], "mem", 9000)), "a");
});

test("one busy second does not throw a bar about", () => {
  const o = new Order();
  o.step([row("a", 900, { cpu: 2 })], "cpu", 0);
  assert.equal(o.step([row("a", 900, { cpu: 42 })], "cpu", 1000).rows[0].cpu, 22);
});

test("the longest bar is the largest row, and a small number is a short bar", () => {
  const w = row("w", 4000, { kind: "windows", cpu: 1 }), a = row("a", 2000, { cpu: 2 });
  assert.equal(bars([a], w, "mem")(w), 1);
  assert.equal(bars([a], w, "mem")(a), 0.5);
  assert.equal(bars([a], w, "cpu")(a), 0.2);
});

test("the line of a minute moves on by one, with a gap where nothing was measured", () => {
  let l = [];
  for (let i = 0; i < 100; i++) l = add(l, i);
  assert.deepEqual([l.length, l[l.length - 1], l[0]], [LAST + 2, 99, 38]);
  assert.deepEqual(add([1, 2], 3, 2), [1, 2, null, null, 3]);
  assert.equal(add([1, 2], 3, 500).filter((v) => v !== null).length, 1);
  assert.deepEqual(at([10, 20, 30], 1), { ago: 0, value: 30 });
  assert.deepEqual(at([10, 20, 30], 59 / 60), { ago: 1, value: 20 });
  assert.deepEqual(at([10, 20, 30], 0), { ago: 60, value: null });
});

test("a piece of the line keeps its shape when a new number comes", () => {
  const pieces = (d) => d.split("C").slice(1).map((p) => p.split(" ").map(Number));
  const a = pieces(path([10, 50, 30], 100)), b = pieces(path([10, 50, 30, 90], 100));
  assert.deepEqual(b[0].map((n, i) => (i % 2 ? n : n + 1)), a[0]); // one step to the left, and the same height
  assert.match(path([null, 5, null, 7, 8], 10), /^M58 50C.*M60 30C/);
  assert.match(path([5, 5], 10, true), /L61 100L60 100Z$/);
  assert.equal(path([], 10), "");
  assert.ok(!path([200, -5], 100).includes("-")); // never out of its box
});

test("the scale of the network is a round number over the line", () => {
  assert.equal(scale([0, 10]), 100e3 * 2);
  assert.equal(scale([3.1e6], [1e6, null]), 5e6);
  assert.equal(scale([9.9e6]), 20e6);
});

test("numbers read as people say them", () => {
  assert.deepEqual([percent(0), percent(0.4), percent(12.6)], ["0%", "<1%", "13%"]);
  assert.deepEqual([room(0), room(150 * MB), room(14.8 * 1024 * MB), room(24 * 1024 * MB), room(1.5 * 1024 ** 4)], ["0 KB", "150 MB", "14.8 GB", "24 GB", "1.5 TB"]);
  assert.deepEqual([speeds(0), speeds(900), speeds(45_300), speeds(999_900), speeds(12.34e6), speeds(480e6)], ["0 KB/s", "0 KB/s", "45 KB/s", "1.0 MB/s", "12.3 MB/s", "480 MB/s"]);
  assert.deepEqual([value(row("a", 300), "mem"), value(row("a", 1, { disk: 2e6 }), "disk"), value(row("a", 1, { gpu: 40 }), "gpu")], ["300 MB", "2.0 MB/s", "40%"]);
  assert.deepEqual([lasts(20), lasts(480), lasts(7200), lasts(7800)], ["1 min", "8 min", "2 h", "2 h 10 min"]);
});

test("the battery says in one line what it does", () => {
  const b = (more) => charge({ percent: 60, plugged: false, charging: false, watts: null, left: null, ...more });
  assert.deepEqual([b({}), b({ watts: 8.25, left: 7800 }), b({ plugged: true, charging: true, watts: 45.2, left: 3000 }), b({ plugged: true }), b({ plugged: true, percent: 100 })],
    ["On battery", "8.3 W, 2 h 10 min left", "45 W, full in 50 min", "Plugged in", "Full"]);
});

test("the top of the page says what is busy", () => {
  const n = { cpu: 5, mem: 5, mem_total: 10, disk: null, gpu: null };
  assert.equal(sentence(n), "Nothing is busy. These apps use the most.");
  assert.equal(sentence({ ...n, cpu: 90 }), "The processor is busy. These apps use the most.");
  assert.equal(sentence({ ...n, cpu: 90, mem: 9.5, disk: 95 }), "The processor, the memory and the disk are busy. These apps use the most.");
});

test("force is offered only when an app that was asked still runs", () => {
  assert.equal(offers(row("a", 1)), "end");
  assert.equal(offers(row("a", 1, { end: false, asked: 9000 })), "");
  assert.equal(offers(row("a", 1, { asked: 4000 })), "wait");
  assert.equal(offers(row("a", 1, { asked: 5000 })), "force");
});

test("the question before force says how many programs end", () => {
  assert.equal(loses(row("a", 1, { count: 9, ends: 7 })), "7 programs end. What is not saved in it is lost.");
  assert.equal(loses(row("a", 1, { ends: 1 })), "1 program ends. What is not saved in it is lost.");
});

test("a bar moves in the lines' own pictures, ends soft, and not for less than a pixel", () => {
  const n = 18, at = stairs(n).match(/linear\((.*)\)/)[1].split(", ").map((x) => x.split(" ").map(parseFloat));
  assert.equal(at.length, n);
  assert.deepEqual([at[0][1], at[n - 1][0], at[n - 1][2]], [0, 1, 100]);
  for (let k = 1; k < n; k++) { assert.ok(at[k][0] > at[k - 1][0]); assert.equal(at[k][1], at[k - 1][2]); }
  assert.ok(at[0][0] > 0.15 && at[n - 1][0] - at[n - 2][0] < 0.01); // it answers at once and lands without a knock
  assert.deepEqual([slide(1), slide(0), slide(0.5), slide(0.5004), slide(0.5013)], [0, -100, -50, -50, -49.8]);
});
