import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DRIFT, GROW, LEAVE, STILL, leaveOf, moveOf } from "../src/lib/shell/moves.ts";

const ALL = ["fade", "area", "slide", "morph", "stack", "breath", "circle", "still"];
const SIDE = 224; // the sidebar
const WINDOWS = [[1294, 800], [2000, 1250], [3440, 1440], [900, 600], [390, 844]];
/** Every move there is: each kind, on and back, with the top or phone bar and beside the sidebar, in small and wide windows. */
const every = (check) => {
  for (const fx of ALL) for (const back of [false, true]) for (const [w, h] of WINDOWS) for (const side of w > 720 ? [false, true] : [false]) {
    const box = side ? { left: SIDE, top: 0, width: w - SIDE, height: h } : { left: 0, top: 0, width: w, height: h };
    const rect = side ? { left: 20, top: 500, width: 190, height: 28 } : { left: w / 2 - 30, top: w > 720 ? 80 : h - 120, width: 60, height: 30 };
    const m = moveOf(fx, { side, back, box, rect, x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 });
    check(m, { fx, back, box, side }, `${fx}${back ? " back" : ""}, ${side ? "sidebar" : "bar"}, ${w} x ${h}`);
  }
};
const still = (f) => !f.transform || f.transform === "none" || /rotate[XY]\(0deg\)$/.test(f.transform);

test("the page that leaves is gone within 80 ms at Normal", () => assert.ok(LEAVE * 1.4 <= 80));

test("the old page is under way from the press on: a little, against the new one, never to the side beside the sidebar, and not at all in Media", () => every((_, { fx, back, side }, name) => {
  const way = leaveOf(fx, { side, back }), [, axis, n] = /^translate([XY])\((-?\d+)px\)$/.exec(way) ?? [];
  if (fx === "still") return assert.equal(way, "none", name);
  assert.ok(Math.abs(n) >= 6 && Math.abs(n) <= 30, `${name}: ${way}`);
  if (side) assert.equal(axis, "Y", name);
  if (fx === "slide") { const first = moveOf(fx, { side, back, box: { left: 0, top: 0, width: 1000, height: 800 }, x: 0, y: 0 }).frames[0].transform; assert.ok(first.includes(`translate${axis}`) && first.includes("-") !== way.includes("-"), name); }
  assert.ok(DRIFT > 2 * LEAVE);
}));

test("the new page comes to rest, and is seen from the start", () => every(({ frames }, { box }, name) => {
  const last = frames.at(-1), circle = /circle\((\d+)px at (-?\d+)px (-?\d+)px\)/.exec(last.clipPath ?? "");
  assert.ok(still(last) && (last.opacity ?? 1) === 1, name);
  if (circle) { const [, r, x, y] = circle.map(Number); assert.ok(r + 1 >= Math.hypot(Math.max(x, box.width - x), Math.max(y, box.height - y)), `${name}: the circle does not cover the room`); }
}));

test("the window is never empty: a page starts as pale as the old one got, or opens over it", () => every(({ frames: [first] }, _, name) => assert.ok(first.clipPath || first.opacity >= STILL, name)));

test("a page that slides in is as large as it stands, or all of it is drawn twice", () => every(({ frames }, { fx }, name) => {
  if (fx !== "breath") for (const f of frames) assert.doesNotMatch(f.transform ?? "", /scale/, name);
}));

test("beside the sidebar no page moves to the side", () => every(({ frames }, { side }, name) => {
  if (side) for (const f of frames) assert.doesNotMatch(f.transform ?? "", /translateX|rotateY/, name);
}));

test("going back goes the other way", () => {
  for (const side of [false, true]) for (const fx of ["slide"]) {
    const at = { side, box: { left: side ? SIDE : 0, top: 0, width: 1070, height: 800 }, x: 0, y: 0 };
    assert.notEqual(moveOf(fx, { ...at, back: true }).frames[0].transform, moveOf(fx, { ...at, back: false }).frames[0].transform, fx);
  }
});

test("Media changes in place: Watch, Read and Games have the same parts at the same places", () => every(({ frames }, { fx }, name) => {
  if (fx === "still") for (const f of frames) assert.ok(still(f) && f.opacity >= 0.4, name);
}));

test("only what the compositor can play moves, and a clip in Overview and Photos", () => every(({ frames }, { fx }, name) => {
  const may = ["transform", "opacity", ...(fx === "circle" || fx === "morph" ? ["clipPath"] : []), ...(fx === "morph" ? ["backgroundColor"] : [])];
  for (const f of [...frames, ...GROW.frames]) for (const k of Object.keys(f)) assert.ok(may.includes(k), `${name}: ${k}`);
}));

test("the page's room starts beside the sidebar", () => {
  assert.match(readFileSync(new URL("../src/routes/+layout.svelte", import.meta.url), "utf8"), /\.side \.stage \{ left: var\(--side\); \}/);
});

test("no page turns in space: with a wallpaper each card then blurred what is behind it for over a second", () => every(({ frames }, _, name) => {
  for (const f of frames) assert.doesNotMatch(f.transform ?? "", /perspective|rotate/, name);
}));
