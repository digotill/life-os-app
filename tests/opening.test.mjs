// The opening: when there is a greeting, how long it takes, that the page waits for it to land, and that it lands on the page's own words.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { ALONE, GREET, alone, mayGreet, nameAt, way, whole } from "../src/lib/shell/opening-logic.ts";

test("only a real start on Overview in the laptop window greets first", () => {
  const start = { desk: true, phone: false, path: "/", search: "", first: false };
  assert.equal(mayGreet(start), true);
  for (const no of [{ desk: false }, { phone: true }, { path: "/plan" }, { search: "?bell" }, { first: true }]) assert.equal(mayGreet({ ...start, ...no }), false, JSON.stringify(no));
});

test("it takes about four seconds at the speed Normal", () => {
  const s = (whole() * 1.4) / 1000;
  assert.ok(s >= 3 && s <= 4.6, `${s} s`);
  assert.ok(alone(3) > nameAt(3) + GREET.name, "the whole greeting stands for a moment");
});

test("the page is hidden until the greeting has landed, then only a circle shows it, as long as the code says", () => {
  const css = readFileSync(new URL("../src/app.css", import.meta.url), "utf8"), greets = readFileSync(new URL("../src/lib/shell/Opening.svelte", import.meta.url), "utf8");
  assert.match(css, /html\[data-opening="alone"\] \.shell > :not\(\.wall\) \{ opacity: 0; \}/, "all but the wallpaper");
  assert.equal(+/:root\[data-opening\]:not\(\[data-held\]\)::view-transition-new\(root\) \{ animation-duration: (\d+)ms/.exec(css)[1], GREET.grow);
  assert.ok(greets.indexOf("await move.finished") < greets.indexOf("pageIn()"), "it lands first");
  assert.ok(!/class="(ground|glow)"/.test(greets), "nothing lies over the wallpaper");
});

test("the greeting lands in the size and the place of the words on the page", () => {
  assert.equal(way({ left: 100, top: 300, height: 50 }, { left: 40, top: 60, height: 50 }), "translate(-60px, -240px) scale(1)");
  assert.equal(way({ left: 0, top: 0, height: 40 }, { left: 0, top: 0, height: 60 }), "translate(0px, 0px) scale(1.5)");
  assert.ok(ALONE > 1);
});
