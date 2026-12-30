import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { registerHooks } from "node:module";
import { EDGE, LEAST, THIN, WIDE as MOST, Way, beside, byWindow, cutOf, dropOf, endOf, fits, footOf, halfQuery, halfSizes, keyed, likeOf, limits, pastAt, placeAt, pulled, rowScale, shutAt } from "../src/lib/shell/split-logic.ts";

// split.svelte.ts runs as it is: a rune is a plain function here, the app and its router are small stand-ins, and a box is a thing with a parent.
const APP = `export const onMount = (f) => f(), dropTip = () => {}, tick = async () => globalThis.draw(), afterSwap = async () => {}, moving = () => false, whenStill = (f) => f(), untrack = (f) => f(), swap = (f) => f(), drawn = async () => {}, nowAt = (h) => h, areaOf = () => {}, subIndex = () => 0,
  isOff = () => false, visibleAreas = (a) => a, countVisit = () => {}, clearFind = () => {}, halfCss = () => {}, placeHalf = (box, half) => globalThis.halves?.push(half), passes = () => {}, noHalves = () => {}, notePage = () => {}, readyPage = async () => {}, ownOf = () => ({}), readyOwn = async () => {},
  whole = { on: false }, here = () => globalThis.asks ?? undefined, asked = () => globalThis.asks, beforeNavigate = () => {}, replaceState = () => {}, match = async (url) => ({ id: globalThis.idOf(url), params: {} }),
  goto = async (h) => globalThis.go(h), pushState = (_, state) => { globalThis.at = { ...globalThis.at, state }; }, AREAS = [], PAGES = [], LEAVE = 0, prefs = { hidden: [], away: [] }, navigating = {};
  export const page = { get url() { return globalThis.at.url; }, get params() { return {}; }, get route() { return globalThis.at.route; }, get state() { return globalThis.at.state; } };`;
const stand = `data:text/javascript,${encodeURIComponent(APP)}`;
registerHooks({ resolve: (s, c, next) => (/^\.\/(split|keep)-logic$/.test(s) ? next(s + ".ts", c) : /^(svelte|\$(app|lib)\/.*|\.\/(here|find|half-css|half-place|moves|ready|routes|strips|whole\.svelte))$/.test(s) ? { url: stand, shortCircuit: true } : next(s, c)) });
globalThis.$state = Object.assign((v) => v, { raw: (v) => v });
globalThis.$derived = (v) => v;
globalThis.location = { origin: "http://x" };
class Box {
  isConnected = true; dataset = {}; scrollTop = 0; classList = { add() {}, remove() {}, toggle() {} }; style = { setProperty() {}, removeProperty() {} };
  constructor(main) { if (main) { this.main = new Box(); this.main.parentElement = this; } }
  querySelector() { return this.main; }
  cloneNode() { return new Box(!!this.main); }
  append(e) { e.parentElement = this; if (this.isHalf) this.main = e; }
  after(b) { b.isHalf = true; }
  contains(e) { return e.parentElement === this; }
  setAttribute() {} addEventListener() {} scrollTo() {} remove() {}
}
globalThis.window = {};
const stage = new Box(true);
globalThis.document = { querySelector: () => stage };
stage.cloneNode = () => Object.assign(new Box(), { isHalf: true });
globalThis.idOf = (url) => url.pathname.replace(/^\/photos\/.*/, "/photos");
const address = (path, state = {}) => { const url = new URL(path, "http://x"); return { url, params: {}, route: { id: idOf(url) }, state }; };
globalThis.go = (path) => { globalThis.at = address(path); draw(); };
globalThis.at = address("/notes");
const { page } = await import(stand), { Kept } = await import("../src/lib/shell/keep.svelte.ts"), { beforeOut, split, steps, twoPages } = await import("../src/lib/shell/split.svelte.ts");
split.roomy = true;
let pages;
/** What the layout does each time a page or a half changes. */
globalThis.draw = () => {
  const one = pages[idOf(at.url)], two = split.on ? pages[split.at?.route.id] : undefined;
  for (const p of Object.values(pages)) if (p !== one && p !== two) p.hide();
  split.shown(one, two);
  one.show(stage.main);
};
const rest = async () => { for (let i = 0; i < 5; i++) await new Promise((r) => setImmediate(r)); };
/** This page in the first half and that one in the second. */
async function pair(first, second, state) {
  pages = Object.fromEntries(["/notes", "/photos", "/clips"].map((id) => { const p = new Kept(id); p.el = new Box(); p.el.parentElement = stage.main; p.el.remove = () => {}; return [id, p]; }));
  split.on = false; split.at = undefined;
  go(first);
  split.at = address(second, state);
  split.measure(0, 1400, 1000, false, true, 0);
  await rest(); draw();
  assert.ok(split.on);
}
const as = (p, f) => { globalThis.asks = p; try { return f(); } finally { globalThis.asks = null; } };

const WIDE = 1422; // a window of 1646 beside the sidebar

test("two pages need room for both", () => {
  assert.ok(fits(1130 - 224), "the smallest window, beside the sidebar");
  assert.ok(!fits(2 * LEAST));
});

test("the line goes from 35 to 65%, and less far in a small window", () => {
  assert.deepEqual(limits(WIDE), [0.35, 0.65]);
  const [from, to] = limits(906);
  assert.ok(from * 906 >= LEAST && (1 - to) * 906 >= LEAST);
  assert.deepEqual(limits(700), [0.5, 0.5]);
});

test("a kept place that makes no sense is the middle", () => {
  for (const bad of [undefined, null, NaN, "0.4", {}]) assert.equal(cutOf(bad, WIDE), 0.5);
  assert.equal(cutOf(0.1, WIDE), 0.35);
  assert.equal(cutOf(0.4, WIDE), 0.4);
});

test("the middle holds the line, and far past the end a page goes", () => {
  assert.equal(pulled(WIDE * 0.51, WIDE).rest, 0.5);
  assert.deepEqual(pulled(WIDE * 0.55, WIDE), { cut: 0.55, rest: 0.55, close: undefined });
  assert.deepEqual(pulled(WIDE * 0.3, WIDE), { cut: 0.3, rest: 0.35, close: undefined }, "a little past the end it comes back");
  assert.equal(pulled(WIDE * 0.1, WIDE).close, "left");
  assert.equal(pulled(WIDE * 0.95, WIDE).close, "right");
});

test("the line is always under the hand, and never jumps", () => {
  let was = pulled(0, WIDE).cut;
  for (let x = 1; x <= WIDE; x++) {
    const { cut } = pulled(x, WIDE);
    assert.ok(cut >= was && cut - was < 3 / WIDE, `${x}`);
    assert.ok(Math.abs(cut * WIDE - x) < 9, `${x}: ${cut * WIDE}`);
    was = cut;
  }
});

test("a half has one layout at every place of the line, and is only scaled", () => {
  for (const room of [810, 906, 1070, WIDE, 1776]) {
    let was = 0;
    for (let c = 0; c <= 1.0001; c += 0.01) for (const side of ["left", "right"]) {
      const p = placeAt(side, Math.min(1, c), room, 1029, 46);
      assert.equal(p.w, likeOf(room));
      if (side === "left") { assert.ok(p.z >= was, `${room} ${c}`); was = p.z; }
    }
  }
  assert.ok(placeAt("left", 0.5, WIDE, 1029, 46).z > 0.88, "in the middle the words have nearly the size they have alone");
  assert.equal(placeAt("left", 0.5, 1776, 1029, 46).z, 1);
  assert.deepEqual([likeOf(906), likeOf(1776), likeOf(4000)], [THIN, 883, MOST]);
  assert.ok(placeAt("left", 0.65, 2200, 1029, 46).z > 1, "a wide half shows it larger");
});

test("both halves fill the room at every place of the line", () => {
  for (let c = 0; c <= 1.0001; c += 0.01) {
    const cut = Math.min(1, c), left = placeAt("left", cut, WIDE, 1029, 30), right = placeAt("right", cut, WIDE, 1029, 30);
    for (const p of [left, right]) {
      assert.ok(Math.abs(p.y + p.h * p.z - 1029) < 0.01, `${cut}: down to the edge of the window`);
      assert.ok(Math.abs(p.y + dropOf(30) * p.z - 30 * (1 - p.z)) < 0.01, `${cut}: its head stands as far under the frame as alone, only smaller`);
    }
    assert.ok(Math.abs(right.x + right.w * right.z - WIDE) < 0.01, `${cut}`);
    const seen = (p) => (p.w - p.under) * p.z, gap = WIDE - seen(left) - seen(right);
    assert.ok(gap > -0.01 && gap < 10.01, `${cut}: ${gap}`);
  }
});

test("one page closes: the other one is laid out once, its letters only grow, and it ends as one page stands", () => {
  const room = 1646, high = 1029, bar = 64, at = (cut) => ({ left: placeAt("left", cut, room, high, bar), right: placeAt("right", cut, room, high, bar) });
  for (const [goes, side, end] of [["right", "left", 1], ["left", "right", 0]]) for (const cut of [0.35, 0.5, 0.65]) {
    const from = { cut, places: at(cut) }, was = from.places[side];
    let far = Math.abs(1 - was.z), left = Infinity;
    for (let i = 0; i <= 40; i++) {
      const now = cut + (end - cut) * (i / 40), stays = shutAt(side, goes, now, from, room, high, bar), other = shutAt(goes, goes, now, from, room, high, bar);
      assert.equal(stays.w, room);
      assert.ok(Math.abs(1 - stays.z) <= far + 1e-9, "it only comes nearer to its full size");
      assert.ok(stays.seen * stays.z <= room + 0.01);
      if (!i) assert.ok(Math.abs(stays.z - was.z) < 1e-9 && Math.abs(stays.x - was.x) < 0.01 && Math.abs(stays.y - was.y) < 0.01, "it starts where it stood");
      far = Math.abs(1 - stays.z);
      assert.deepEqual([other.w, other.z, other.x, other.y], [from.places[goes].w, from.places[goes].z, from.places[goes].x, from.places[goes].y], "the line runs over the one that goes");
      assert.ok(other.seen <= left + 1e-9); left = other.seen;
    }
    const last = shutAt(side, goes, end, from, room, high, bar);
    assert.deepEqual([last.x, last.z, last.seen].map((n) => Math.round(n * 1000) / 1000), [0, 1, room]);
    assert.equal(shutAt(goes, goes, end, from, room, high, bar).seen, 0);
  }
});

test("the line is pulled past its last place: the page that stays never grows past the size it had there, and goes on from it when let go", () => {
  for (const room of [1070, 1422, 2400]) {
    const [from, to] = limits(room), high = 1000, bar = 46;
    assert.equal(pastAt(to, room, high, bar), undefined); assert.equal(pastAt(from, room, high, bar), undefined);
    for (const [goes, side, end, last] of [["right", "left", 1, to], ["left", "right", 0, from]]) {
      const was = placeAt(side, last, room, high, bar), most = Math.max(1, was.z);
      for (const cut of [last + (end - last) * 0.001, last + (end - last) * 0.5, end]) {
        const past = pastAt(cut, room, high, bar), now = shutAt(side, goes, cut, past, room, high, bar);
        assert.equal(past.goes, goes); assert.equal(now.w, room); assert.ok(now.z <= most + 1e-9, `${now.z} at ${cut}`);
        const let_go = shutAt(side, goes, cut, { goes, cut, places: { [side]: now, [goes]: shutAt(goes, goes, cut, past, room, high, bar) } }, room, high, bar);
        assert.ok(Math.abs(let_go.z - now.z) < 1e-9 && Math.abs(let_go.seen - now.seen) < 1e-6);
      }
    }
  }
});

test("keys move the line", () => {
  assert.equal(keyed("ArrowRight", 0.5, WIDE), 0.52);
  assert.equal(keyed("End", 0.5, WIDE), 0.65);
  assert.equal(keyed("Enter", 0.4, WIDE), 0.5);
  assert.equal(keyed("a", 0.4, WIDE), undefined);
});

test("a page is put beside the one that was open", () => {
  const plan = { id: "/plan" }, notes = { id: "/notes" }, money = { id: "/money" };
  assert.equal(beside({ left: plan }, notes, "right", undefined), plan);
  assert.equal(beside({ left: plan }, plan, "left", money), money, "the open page goes beside the one before");
  assert.equal(beside({ left: plan }, plan, "left", undefined), undefined, "and stands alone when there is none");
  assert.equal(beside({ left: plan, right: notes }, money, "right", undefined), plan);
  assert.equal(beside({ left: plan, right: notes }, notes, "left", undefined), plan, "it stood on the other side: they change places");
  assert.equal(beside({ left: plan, right: notes }, notes, "right", undefined), plan);
});

test("each half goes back by itself", () => {
  const way = new Way();
  assert.equal(way.go(-1, "/a"), undefined);
  way.on("/a"); way.on("/b");
  assert.equal(way.go(-1, "/c"), "/b");
  assert.equal(way.go(-1, "/b"), "/a");
  assert.equal(way.go(1, "/a"), "/b");
  way.on("/b");
  assert.equal(way.go(1, "/x"), undefined, "a new page ends the way ahead");
});

test("a size of the window is a size of the half", () => {
  assert.ok(byWindow("height: 36vh") && byWindow("width: min(420px, 36vw)") && byWindow("height: calc(100dvh - 10px)") && !byWindow("width: 36px"));
  assert.equal(halfSizes("width: calc(100vw - 16px); height: 100dvh; max-width: 100dvw"), "width: calc(100cqw - 16px); height: 100cqh; max-width: 100cqw");
});

test("a half gets what a window gets that is a little narrower than usual, and never the layout of a phone", () => {
  assert.equal(halfQuery("(max-width: 1180px)"), "(max-width: 956px)");
  assert.equal(halfQuery("(width <= 1180px)"), "(max-width: 956px)", "as the built app writes it");
  assert.equal(halfQuery("(min-width: 721px) and (max-width: 1240px)"), "(min-width: 497px) and (max-width: 1016px)");
  for (const q of ["(max-width: 720px)", "(min-width: 721px)", "(hover: hover) and (pointer: fine)", "(hover: none), (max-width: 900px)", "print"]) assert.equal(halfQuery(q), undefined, q);
});

test("a router that is made in another way leaves one page, as before", () => {
  const was = Object.getOwnPropertyDescriptor(page, "state");
  Object.defineProperty(page, "state", { configurable: true, value: {} });
  twoPages();
  assert.equal(split.able, false);
  assert.equal(page.url, at.url);
  Object.defineProperty(page, "state", was);
  twoPages();
  assert.equal(split.able, true);
});

test("the router comes to the page beside it: that page has the whole room", async () => {
  await pair("/notes", "/photos");
  const { "/photos": photos } = pages;
  assert.notEqual(photos.el.parentElement, stage.main);
  const { moved } = photos;
  go("/photos?show=private");
  await rest();
  assert.deepEqual([split.on, split.at, photos.at, photos.on], [false, undefined, undefined, true]);
  assert.equal(photos.el.parentElement, stage.main, "not in the box that is gone");
  assert.equal(photos.moved, moved + 1, "what holds on to its box hears of it");
});

test("the page that waits is opened under another address: it stands alone", async () => {
  await pair("/notes", "/photos");
  split.measure(0, 1400, 1000, false, false, 0); // something needs the whole window
  await rest(); draw();
  assert.ok(!split.on && split.at);
  go("/photos?show=private");
  split.measure(0, 1400, 1000, false, true, 0);
  await rest();
  assert.deepEqual([split.on, split.at], [false, undefined]);
});

test("an open folder belongs to its half, and Back there closes it first", async () => {
  await pair("/notes", "/clips");
  const { "/notes": notes, "/clips": clips } = pages, trail = as(clips, steps), state = (p) => as(p, () => page.state);
  trail.push({ clips: "Halo" });
  assert.deepEqual([state(clips), state(notes), trail.state], [{ clips: "Halo" }, {}, { clips: "Halo" }]);
  globalThis.at = { ...at, state: { disk: "C" } }; draw();
  assert.deepEqual([state(clips), state(notes)], [{ clips: "Halo" }, { disk: "C" }]);
  split.step(-1);
  await rest(); draw();
  assert.deepEqual([state(clips), split.at.route.id, state(notes)], [{}, "/clips", { disk: "C" }]);
  await pair("/notes", "/clips", { clips: "Halo" }); // it was open when the page came here
  split.step(-1);
  assert.deepEqual(split.at.state, {});
});

test("Back in the second half tells what locks", async () => {
  const heard = [];
  beforeOut((stays) => heard.push(stays));
  await pair("/notes", "/photos");
  split.second = true;
  const to = address("/photos/albums");
  split.takes({ to, cancel() {} });
  await rest();
  assert.deepEqual([split.at.url.pathname, heard], ["/photos/albums", []], "the router tells of this one");
  split.step(-1);
  await rest();
  assert.deepEqual([split.at.url.pathname, heard], ["/photos", [true]]);
});

test("both rows of tabs have one size wherever the line is, and the one that stays comes to its full size", () => {
  const two = (cut, room = 1422) => ({ left: placeAt("left", cut, room, 1029, 46), right: placeAt("right", cut, room, 1029, 46) });
  for (const top of [false, true]) {
    for (let cut = 0.35; cut <= 0.65; cut += 0.05) { const n = rowScale(two(cut), top); assert.ok(n > Math.min(two(cut).left.z, two(cut).right.z) && n <= 1, `${cut}: ${n}`); }
    let was = rowScale(two(0.65), top);
    for (let cut = 0.65; cut <= 1; cut += 0.005) { const z = rowScale(two(cut), top); assert.ok(z >= was - 1e-9 && z - was < 0.02, `${cut}: ${was} to ${z}`); was = z; }
    assert.ok(rowScale(two(1), top) > 0.999 && rowScale(two(0), top) > 0.999);
  }
});

test("the tabs stand at the right end of their half, and never under the window's buttons", () => {
  const room = 1422, corner = 140;
  for (let c = 0; c <= 1.0001; c += 0.01) for (const side of ["left", "right"]) {
    const p = placeAt(side, Math.min(1, c), room, 1029, 46), edge = side === "right" ? room : (p.w - p.under) * p.z, end = edge - endOf(p, side, room, corner);
    assert.ok(end <= room - corner + 0.01 && end <= edge - EDGE + 0.01, `${side} ${c}: ${end}`);
  }
  assert.equal(endOf(placeAt("left", 0.5, room, 1029, 46), "left", room, corner), EDGE);
  assert.equal(endOf(placeAt("right", 0.5, room, 1029, 46), "right", room, 0), EDGE, "the top bar holds the buttons itself");
});

test("a name that the halves register is used by nobody else: --x would stand still in every switch and drawing", () => {
  const all = fs.readdirSync(new URL("../src", import.meta.url), { recursive: true }).map(String).filter((f) => /\.(css|svelte|ts)$/.test(f));
  const read = (f) => fs.readFileSync(new URL(`../src/${f.replaceAll("\\", "/")}`, import.meta.url), "utf8");
  const names = [...read("lib/shell/split.css").matchAll(/@property (--[\w-]+)/g)].map((m) => m[1]);
  assert.equal(names.length, 3);
  for (const f of all.filter((f) => !/split\.(css|svelte\.ts)$/.test(f))) for (const n of names) assert.ok(!new RegExp(`${n}(?![\\w-])`).test(read(f)), `${n} stands in ${f} too`);
});

test("a scrolled page ends at the foot of its tabs, and its title stands under them", () => {
  for (const [top, bar, title] of [[true, 64, 126], [false, 46, 66]]) for (const room of [1070, 1294, 1422, 1646]) for (let cut = 0.35; cut <= 0.65; cut += 0.05) {
    const two = { left: placeAt("left", cut, room, 1029, bar), right: placeAt("right", cut, room, 1029, bar) }, z = rowScale(two, top);
    for (const p of [two.left, two.right]) assert.ok(footOf(p, z, top) <= title + dropOf(bar) + 4, `${top ? "top" : "side"} ${room} ${cut}: ${footOf(p, z, top)} over ${title + dropOf(bar)}`);
  }
});
