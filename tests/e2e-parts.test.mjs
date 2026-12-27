// The full app test in three windows (scripts/e2e/all.sh): every check has one part, and none is lost or counted twice.
import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { around, CHAINS, COUNT, key, ONE, partOf } from "../scripts/e2e/parts.mjs";
import { compare, join, pick, read } from "../scripts/e2e/all.mjs";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const all = JSON.parse(execFileSync(process.execPath, [here("../scripts/e2e/e2e.mjs"), here("sample"), "--list"], { encoding: "utf8", maxBuffer: 1 << 26 }));
const keys = all.map(key), at = (k) => all.find((s) => key(s) === k)?.part;

test("every check has one part, and no part is empty", () => {
  assert.ok(all.length > 480, `${all.length}`);
  assert.equal(new Set(keys).size, keys.length);
  for (let p = 1; p <= COUNT; p++) assert.ok(all.filter((s) => s.part === p).length > 100);
  assert.ok(all.every((s) => s.part >= 1 && s.part <= COUNT));
  assert.equal(partOf({ page: "/brand-new", name: "loads", code: "" }), undefined);
});

test("focus, clipboard, tray and PC pages are in part 1", () => {
  for (const s of all) if (s.one || /^\/pc(\/|$)/.test(s.page)) assert.equal(s.part, 1, key(s));
  assert.ok(all.filter((s) => s.one).length > 15 && ONE.test("i.focus()") && !ONE.test('new Event("focus")'));
});

test("checks that need each other are in one part, in their order", () => {
  for (const c of CHAINS.map((c) => c.filter((k) => k !== "@1"))) {
    const i = c.map((k) => keys.indexOf(k));
    assert.ok(i.every((n, j) => n >= 0 && (!j || n > i[j - 1])), `gone or in another order: ${c.join("; ")}`);
    assert.equal(new Set(c.map(at)).size, 1, c.join("; "));
  }
});

test("a made-up thing is made, used and cleared away in one part", () => {
  // The same words, but another file or another list: they never meet.
  const APART = { "E2E goal": "a goal of Plan and a number of Overview", "E2E goal two": "the same two", "E2E step": "a goal's step and a line of the Sunday reset", "E2E routine": "gym and self-care", "E2E away": "a calendar event and a trip", "E2E comma": "a gym exercise and an amount of money", "E2E Tones": "songs that each window makes in a folder of its own" };
  const by = {};
  for (const s of all) for (const w of s.made) (by[w] ??= new Set()).add(s.part);
  assert.ok(Object.keys(by).length > 60);
  for (const [w, parts] of Object.entries(by)) if (!APART[w]) assert.equal(parts.size, 1, `${w} is in parts ${[...parts]}`);
});

const some = [{ page: "/a", name: "one", part: 1 }, { page: "/a", name: "two", part: 1 }, { page: "/b", name: "three", part: 2 }];
const row = (page, action, pass = true, why = "") => ({ page, action, pass, why, ms: 5 });
const good = [{ part: 1, done: true, rows: [row("/a", "one"), row("/a", "two")] }, { part: 2, done: true, rows: [row("/b", "three")] }];

test("the parts are joined, and a check that is lost, doubled or unknown is an error", () => {
  assert.deepEqual(join(some, good).faults, []);
  assert.deepEqual(join(some, good).rows.map((r) => [key({ page: r.page, name: r.action }), r.pass, r.part]), [["/a | one", true, 1], ["/a | two", true, 1], ["/b | three", true, 2]]);
  const lost = join(some, [good[0], { part: 2, done: false, rows: [] }]);
  assert.equal(lost.faults.length, 2);
  assert.deepEqual([lost.rows[2].pass, lost.rows[2].why], [false, "did not run"]);
  const twice = join(some, [good[0], { ...good[1], rows: [row("/b", "three"), row("/a", "one", false, "broken")] }]);
  assert.match(twice.faults.join(), /Ran 2 times, in part 1 and 2: \/a \| one/);
  assert.equal(twice.rows[0].pass, false, "a pass never hides a fail");
  assert.match(join(some, [good[0], { ...good[1], rows: [row("/b", "three"), row("/c", "new")] }]).faults.join(), /Not in the list: \/c \| new/);
});

test("a part that died keeps what it did", () => {
  const r = read('{"page":"/a","action":"one","pass":true,"ms":7}\n{"page":"/a","act');
  assert.deepEqual([r.rows.length, r.done, r.ms], [1, false, 7]);
  assert.deepEqual([read('{"done":true,"ms":9}\n').done, read("").done], [true, false]);
});

test("--again takes the page of a failed check and what it needs, and hides nothing", () => {
  const last = [row("/a", "one"), { ...row("/a", "two", false, "late"), part: 1 }, row("/b", "three")];
  assert.deepEqual(pick(some, last), ["/a | one", "/a | two"]);
  const near = around(all, ["/plan/travel | pack add"]).map(key);
  for (const k of ["/plan/travel | create", "/plan/travel | hide Learning", "/ | search omits Learning", "/plan/travel | show Learning"]) assert.ok(near.includes(k), k);
  assert.ok(!near.includes("/settings | name"));
  assert.deepEqual(compare(last, [row("/a", "one"), row("/a", "two")]).map((l) => l.how), ["only with others"]);
  assert.deepEqual(compare(last, [row("/a", "one", false, "new"), row("/a", "two", false, "late")]).map((l) => [l.key, l.how]), [["/a | two", "FAIL"], ["/a | one", "FAIL"]]);
  assert.deepEqual(compare([{ ...row("/b", "three", false, "did not run"), part: 2 }], [row("/b", "three")]).map((l) => l.how), ["now passed"]);
});
