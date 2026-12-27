// The opening: when there is a greeting, how long it takes, that it holds no card back, and that it lands on the page's own words.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { ALONE, GREET, alone, mayGreet, nameAt, way, whole } from "../src/lib/shell/opening-logic.ts";

test("only a real start on Overview in the laptop window greets first", () => {
  const start = { desk: true, phone: false, path: "/", search: "", first: false };
  assert.equal(mayGreet(start), true);
  for (const no of [{ desk: false }, { phone: true }, { path: "/plan" }, { search: "?bell" }, { first: true }]) assert.equal(mayGreet({ ...start, ...no }), false, JSON.stringify(no));
});

test("it takes about four seconds at the speed Normal, and the greeting is home before the last card", () => {
  const s = (whole() * 1.4) / 1000;
  assert.ok(s >= 3 && s <= 4.6, `${s} s`);
  assert.ok(GREET.glide < GREET.last);
  assert.ok(alone(3) > nameAt(3) + GREET.name, "the whole greeting stands for a moment");
});

test("the last card is in its place when the opening ends", () => {
  const css = readFileSync(new URL("../src/app.css", import.meta.url), "utf8");
  const [, ms, first, by] = /html\[data-opening\] \.rise \{ animation: arrive (\d+)ms [^;]*; animation-delay: calc\((\d+)ms \+ var\(--d, 0ms\) \* ([\d.]+)\)/.exec(css).map(Number);
  assert.ok(first + 210 * by + ms <= GREET.last, "the button More comes at 210 ms");
});

test("the greeting lands in the size and the place of the words on the page", () => {
  assert.equal(way({ left: 100, top: 300, height: 50 }, { left: 40, top: 60, height: 50 }), "translate(-60px, -240px) scale(1)");
  assert.equal(way({ left: 0, top: 0, height: 40 }, { left: 0, top: 0, height: 60 }), "translate(0px, 0px) scale(1.5)");
  assert.ok(ALONE > 1);
});
