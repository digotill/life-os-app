import { test } from "node:test";
import assert from "node:assert/strict";

// A page in a half, 0.75 of its size, with its corner at 924,8. The browser's own classes are small stand-ins.
class Rect { constructor(x, y, width, height) { Object.assign(this, { x, y, width, height, left: x, top: y, right: x + width, bottom: y + height }); } }
globalThis.DOMRect = Rect;
class Node {}
class Element extends Node {
  constructor(rect, up, cls = "") { super(); this.rect = rect; this.up = up; this.classes = cls.split(" "); this.classList = { contains: (c) => this.classes.includes(c) }; }
  closest(q) { let e = this; while (e && !e.classes.includes(q.slice(1))) e = e.up; return e ?? null; }
  querySelector() { return this.whole ?? null; }
}
Object.defineProperty(Element.prototype, "getBoundingClientRect", { configurable: true, writable: true, value() { return this.rect; } });
Object.defineProperty(Element.prototype, "getClientRects", { configurable: true, writable: true, value() { return [this.rect]; } });
class Range { get commonAncestorContainer() { return this.in; } }
class MouseEvent { constructor(type, target, at, buttons = 0) { Object.assign(this, { type, target, at, buttons }); } }
for (const [k, i] of [["clientX", 0], ["clientY", 1]]) Object.defineProperty(MouseEvent.prototype, k, { configurable: true, get() { return this.at[i]; } });
class Document {}
Object.defineProperty(Document.prototype, "elementFromPoint", { configurable: true, writable: true, value(x, y) { return [x, y]; } });
const hears = {};
Object.assign(globalThis, { Node, Element, Range, MouseEvent, Document, window: globalThis, document: Object.assign(new Document(), { documentElement: { clientWidth: 1646, clientHeight: 1029 } }), addEventListener: (n, f) => (hears[n] = f), removeEventListener: (n) => delete hears[n] });
Object.defineProperty(globalThis, "innerWidth", { configurable: true, get: () => 1646 });
const { boxOf, elementAt, halfOf, noHalves, placeHalf, roomOf, spotOf } = await import("../src/lib/shell/half-place.ts");

const box = new Element(new Rect(924, 8, 705, 1021), undefined, "duo stage"), layers = new Element(box.rect, box, "layers"), card = new Element(new Rect(954, 98, 300, 150), layers), chrome = new Element(new Rect(12, 60, 200, 44));
const half = { x: 924, y: 8, z: 0.75, w: 940, h: 1361 };

test("a page in a half hears its own pixels, the frame those of the window", () => {
  placeHalf(box, half);
  const r = card.getBoundingClientRect();
  assert.deepEqual([r.left, r.top, r.width, r.height], [40, 120, 400, 200]);
  assert.deepEqual([boxOf(card).left, boxOf(card).width], [954, 300]);
  assert.equal(chrome.getBoundingClientRect().left, 12);
  const e = new MouseEvent("click", card, [999, 158]);
  assert.deepEqual([e.clientX, e.clientY], [100, 200]);
  assert.deepEqual(spotOf(e), { x: 999, y: 158 });
  assert.deepEqual([roomOf(card).w, roomOf(chrome).w], [940, 1646]);
  noHalves();
});

test("a drag that leaves its half still speaks to the page it began in", async () => {
  placeHalf(box, half);
  hears.pointerdown(new MouseEvent("pointerdown", card, [999, 158], 1));
  assert.equal(new MouseEvent("pointermove", chrome, [99, 158], 1).clientX, -1100);
  hears.pointerup();
  await new Promise((r) => setTimeout(r, 5));
  assert.equal(new MouseEvent("pointermove", chrome, [99, 158]).clientX, 99);
  noHalves();
});

test("what a page shows over the whole window is not in the half", () => {
  placeHalf(box, half);
  layers.whole = {};
  assert.equal(halfOf(card), undefined);
  assert.equal(innerWidth, 940);
  box.whole = {};
  assert.equal(innerWidth, 1646, "a film over both halves measures by its half");
  layers.whole = box.whole = undefined;
  assert.equal(halfOf(card), half);
  noHalves();
});

test("with one page the browser is as it was", () => {
  const { getBoundingClientRect: was } = Element.prototype;
  placeHalf(box, half);
  assert.notEqual(Element.prototype.getBoundingClientRect, was);
  noHalves();
  assert.equal(Element.prototype.getBoundingClientRect, was);
  assert.equal(card.getBoundingClientRect().left, 954);
  assert.deepEqual(elementAt(5, 6), [5, 6]);
  assert.deepEqual(hears, {});
});
