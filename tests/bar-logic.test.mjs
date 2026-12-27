import { test } from "node:test";
import assert from "node:assert/strict";
import { BAR, barAway, keyboardCame } from "../src/lib/shell/bar-logic.ts";
import { AREAS, areaOf } from "../src/lib/nav.ts";
import { sheetGoes } from "../src/lib/ui/sheet.ts";

test("a page lights its bar item, every other page lights More", () => {
  const lit = (p) => BAR.find((id) => id === areaOf(p)?.id) ?? "more";
  assert.deepEqual(["/", "/updates", "/overview/habits", "/calendar/week", "/plan/focus", "/photos/albums"].map(lit), ["overview", "overview", "overview", "calendar", "plan", "photos"]);
  for (const p of ["/settings", "/jarvis", "/journal"]) assert.equal(lit(p), "more", p);
  for (const id of BAR) assert.ok(AREAS.some((a) => a.id === id), id);
});

test("the bar hides going down, shows going up and near the top", () => {
  assert.equal(barAway(100, 140), true);
  assert.equal(barAway(140, 100), false);
  assert.equal(barAway(300, 304), undefined);
  assert.equal(barAway(60, 10), false);
});

test("a sheet closes on a flick down or past a third", () => {
  assert.equal(sheetGoes(40, 0.9, 600), true);
  assert.equal(sheetGoes(250, 0, 600), true);
  assert.equal(sheetGoes(100, 0, 600), false);
  assert.equal(sheetGoes(250, -0.5, 600), false);
  assert.equal(sheetGoes(0, 1, 600), false);
});

test("the keyboard is told by the window's height, an address bar is not one", () => {
  assert.equal(keyboardCame(891, 560), true);
  assert.equal(keyboardCame(560, 891), false);
  assert.equal(keyboardCame(891, 835), undefined);
});
