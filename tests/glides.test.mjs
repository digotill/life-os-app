// What a press opens, closes or moves: how far each part glides, which line is an old one written anew, and what is a change of view.
import { test } from "node:test";
import assert from "node:assert/strict";
import { alike, anew, around, byPlace, byWords, covers, FAR, isCard, shift, views, startOf } from "../src/lib/ui/glide-logic.ts";

const box = (top, left = 0, height = 40) => ({ top, left, width: 300, height });

test("a part that moved up or down glides from where it was seen", () => {
  assert.deepEqual(shift(box(100), box(260), 800), { x: 0, y: -160 });
  assert.deepEqual(shift(box(260), box(100), 800), { x: 0, y: 160 });
  assert.deepEqual(shift(box(100), box(100.4), 800), { x: 0, y: 0 });
});

test("a part that is out of view, new, hidden or went sideways stands at once", () => {
  assert.equal(shift(box(900), box(1200), 800), null);
  assert.equal(shift(box(-90), box(-300), 800), null);
  assert.equal(shift(box(100), box(200, 340), 800), null);
  assert.equal(shift(box(100), box(0, 0, 0), 800), null);
});

test("nothing glides farther than 240 px: the foot of the Calendar fades in at its new place", () => {
  assert.equal(shift(box(100), box(100 + FAR + 1), 800), "far");
  assert.equal(shift(box(547), box(100), 800), "far");
  assert.equal(shift(box(5000), box(700), 800), "far");
  assert.deepEqual(shift(box(100), box(100 + FAR), 800), { x: 0, y: -FAR });
});

test("a card that changed its column glides both ways, a chip does not", () => {
  const right = { top: 230, left: 880, width: 540, height: 380 }, below = { top: 910, left: 200, width: 660, height: 380 };
  assert.deepEqual(shift(right, below, 1029, true), { x: 680, y: -680 });
  assert.equal(shift(right, below, 1029), null, "the tiles of a wall that close a gap have their own moves");
  assert.equal(shift(box(100), box(140, 340), 800, true), null);
});

test("a line that is written anew is the same line, by its words or by its place", () => {
  const p = (e, top, text, tag = "LI") => ({ e, tag, text, box: box(top) });
  assert.deepEqual(byWords([p("a", 0, "Milk")], [p("b", 200, "Milk")]), [["a", "b"]]);
  assert.deepEqual(byPlace([p("a", 40, "2 left")], [p("b", 41, "1 left")]), [["a", "b"]]);
  assert.deepEqual(byPlace([p("a", 40, "Milk")], [p("b", 200, "Bread")]), []);
  assert.deepEqual(byWords([p("a", 40, "Milk")], [p("b", 40, "Milk", "FORM")]), []);
  assert.deepEqual(byWords([p("a", 0, "Milk"), p("c", 40, "Milk")], [p("b", 0, "Milk")]), [["a", "b"]]);
});

test("a view that takes the place of another one is no line", () => {
  assert.ok(views(box(100, 0, 400), box(140, 40, 300)));
  assert.ok(!views(box(100), box(100)), "lines");
  assert.ok(!views(box(100, 0, 400), box(520, 0, 400)), "one under the other");
  assert.ok(!covers(box(100, 0, 300), box(320, 0, 300)), "less than a third");
  // Ten lines of one month and nine of the next are two views, though each line is low.
  assert.ok(views(around(Array.from({ length: 10 }, (_, i) => box(100 + 46 * i))), around(Array.from({ length: 9 }, (_, i) => box(90 + 46 * i)))));
});

test("a tall card written anew with one more tick is the same card, another trip is not", () => {
  const p = (text, top = 100) => [{ e: text, tag: "SECTION", text, box: box(top, 0, 420) }];
  const kitchen = "Kitchen 3 of 5 done Wipe the counters Mop the floor Empty the bin Clean the oven Wash the towels";
  assert.ok(anew(p(kitchen), p(kitchen.replace("3 of", "4 of"))));
  assert.ok(!anew(p(kitchen), p(kitchen, 160)), "it stands somewhere else");
  assert.ok(!anew(p("Lisbon long weekend 12 to 15 Jan Passport Charger Walking shoes Sunglasses"), p("Kyoto in spring 3 to 12 Apr Passport Rail pass")));
  assert.ok(!alike("", "Kyoto"));
});

test("a way longer than the window starts close to its goal, a shorter one is seen whole", () => {
  assert.equal(startOf(0, 2000, 800), 1880);
  assert.equal(startOf(2000, 0, 800), 120);
  assert.equal(startOf(300, 1100, 800), 300);
  assert.equal(startOf(1100, 900, 800), 1100);
});

test("a card is followed to another column, a line is not", () => {
  const box = (width, height) => ({ top: 0, left: 0, width, height });
  assert.ok(isCard(box(400, 220)));
  assert.ok(!isCard(box(400, 40)) && !isCard(box(90, 220)));
});
