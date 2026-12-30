import { test } from "node:test";
import assert from "node:assert/strict";
import { EIGHT, HOLD, shares, sure, LAST, Order, add, busy, charge, chip, lasts, loses, offers, path, percent, room, scale, speeds, tint, value } from "../src/lib/pc/activity-logic.ts";

const MB = 1 << 20;
const row = (key, mb, more = {}) => ({ key, icon: null, name: key, kind: "app", part: "", tool: false, cpu: 0, mem: mb * MB, disk: 0, gpu: 0, count: 1, end: true, asked: null, ends: 0, ...more });
const keys = (o) => o.map((r) => r.key).join("");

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

test("another sort is there at once, and eight are the most", () => {
  const o = new Order(), all = [row("a", 900, { cpu: 1 }), row("b", 500, { cpu: 30 })];
  assert.equal(keys(o.step(all, "mem", 0)), "ab");
  assert.equal(keys(o.step(all, "cpu", 100)), "ba");
  assert.equal(new Order().step(Array.from({ length: 12 }, (_, i) => row(`${i} `, 900 - i)), "mem", 0).length, EIGHT);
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
  assert.equal(o.step([row("a", 900, { cpu: 42 })], "cpu", 1000)[0].cpu, 22);
});

test("a number is tinted beside the largest of its column, and a small one hardly", () => {
  const a = row("a", 4000, { cpu: 1 }), b = row("b", 2000, { cpu: 2 });
  assert.deepEqual([tint([a, b], a, "mem"), tint([a, b], b, "mem"), tint([a, b], b, "cpu"), tint([a, b], a, "disk")], [1, 0.5, 0.2, 0]);
});

test("the line of a minute moves on by one, with a gap where nothing was measured", () => {
  let l = [];
  for (let i = 0; i < 100; i++) l = add(l, i);
  assert.deepEqual([l.length, l[l.length - 1], l[0]], [LAST + 1, 99, 99 - LAST]);
  assert.deepEqual(add([1, 2], 3, 2), [1, 2, null, null, 3]);
  assert.equal(add([1, 2], 3, 500).filter((v) => v !== null).length, 1);
});

test("the line ends on the right, breaks at a gap and stays in its box", () => {
  assert.match(path([null, 5, 6, null, 7, 8], 10), /^M26 50C.*27 40M29 30C.* 30 20$/);
  assert.match(path([5, 5], 10, true), /L30 100L29 100Z$/);
  assert.deepEqual([path([], 10), path([4], 10)], ["", ""]);
  assert.ok(!path([200, -5], 100).includes("-"));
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

test("the battery says in a few words what it does", () => {
  const b = (more) => charge({ percent: 60, plugged: false, charging: false, watts: null, left: null, ...more });
  assert.deepEqual([b({}), b({ left: 7800 }), b({ plugged: true, charging: true, left: 3000 }), b({ plugged: true }), b({ plugged: true, percent: 100 })], ["On battery", "2 h 10 min left", "Full in 50 min", "Plugged in", "Full"]);
});

test("what is busy stays busy until it has calmed down", () => {
  const n = { cpu: 60, mem: 5, mem_total: 10, disk: null, gpu: null };
  assert.deepEqual([busy(n, []), busy(n, ["cpu"]), busy({ ...n, cpu: 40 }, ["cpu"]), busy({ ...n, cpu: 90, mem: 9.5, gpu: 85 }, [])], [[], ["cpu"], [], ["cpu", "mem", "gpu"]]);
});

test("a chip goes without its maker", () => {
  assert.deepEqual(["AMD Ryzen 7 7840U", "Intel Core i7-9750H", "AMD Radeon 780M", "NVIDIA GeForce RTX 3050", "Example"].map(chip), ["Ryzen 7 7840U", "i7-9750H", "Radeon 780M", "RTX 3050", "Example"]);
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

test("what has no window, is a tool or is Life OS asks first, and an administrator only when he wants more", () => {
  const no = { end: false }, of = (o, more) => offers(row("a", 1, { ...no, ...o }), more);
  assert.deepEqual([of({ kill: true }), of({ kind: "life" }), of({ admin: true }), of({ admin: true }, true), of({}, true)], ["sure", "sure", "", "sure", ""]);
  assert.match(sure(row("a", 1, { admin: true })), /Windows asks/);
  assert.match(sure(row("a", 1, { kind: "life" })), /saves first/);
});

test("the bar says who uses how much", () => {
  const s = (mem, cpu, disk) => ({ mem, cpu, disk, gpu: 0, count: 1 }), n = { mem_total: 16 * 1024 * MB, sums: { apps: s(4096 * MB, 30, 0), windows: s(3072 * MB, 5, 0), back: s(1024 * MB, 1, 0) } };
  assert.deepEqual(shares(n, "mem").map((p) => [p.label, p.value, p.far]), [["Apps", "4.0 GB", 0.25], ["Windows", "3.0 GB", 0.1875], ["Background", "1.0 GB", 0.0625], ["Free", "8.0 GB", 0.5]]);
  assert.deepEqual(shares(n, "cpu").map((p) => p.far), [0.3, 0.05, 0.01]);
  assert.deepEqual([shares(n, "disk").map((p) => p.far), shares({ ...n, sums: undefined }, "mem")], [[0, 0, 0], []]);
});
