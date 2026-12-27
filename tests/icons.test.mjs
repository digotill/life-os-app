import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DRAWN } from "../src/lib/icons/drawings.ts";
import { OTHERS } from "../src/lib/icons/others.ts";
import { MOVES, moveOf } from "../src/lib/icons/moves.ts";
import { areaOfIcon, drawnOf } from "../src/lib/icons/logic.ts";
import { AREAS, PAGES } from "../src/lib/nav.ts";
import { CATEGORIES } from "../src/lib/home/home-logic.ts";
import { SECTIONS } from "../src/lib/life/learning-logic.ts";

const read = (f) => readFileSync(new URL(`../src/${f}`, import.meta.url), "utf8");
/** The tabs written in a page: the first word of each pair on the line that holds `mark`. */
const inPage = (f, mark, end = "\n", each = /\["([a-z]+)", /g) => { const s = read(f), at = s.indexOf(mark); assert.ok(at > 0, `${f} has no ${mark}`); return [...s.slice(at, s.indexOf(end, at)).matchAll(each)].map((m) => m[1]); };

test("every area, page and tab of a menu has an icon", () => {
  for (const a of AREAS) assert.ok(drawnOf(DRAWN, a.id), a.label);
  for (const p of PAGES) assert.ok(DRAWN[p.href], p.label);
  for (const t of ["more", "tutorial"]) assert.ok(DRAWN[t], t);
});

test("every tab inside a page has an icon", () => {
  const rows = {
    "/learning": SECTIONS.map((s) => s.id),
    "/shopping/have": [...CATEGORIES, "other"],
  };
  assert.deepEqual(Object.values(rows).map((r) => r.length), [3, 6]);
  for (const [page, tabs] of Object.entries(rows)) for (const t of tabs) assert.ok(DRAWN[`${page}#${t}`] ?? DRAWN[`${page}/${t}`], `${page}#${t}`);
  const settings = read("routes/settings/+page.svelte"), parts = [...settings.matchAll(/<Part id="(\w+)" \{\.\.\.part\("(\w+)"\)\}/g)];
  assert.equal(parts.length, 6);
  for (const [, icon] of read("lib/settings/PcParts.svelte").matchAll(/<Part id="\w+"[^>]* icon="([^"]+)"/g)) assert.ok(DRAWN[icon], icon);
  for (const [, id, same] of parts) {
    assert.equal(id, same);
    assert.ok(new RegExp(`\\b${id}: "`).test(settings), `${id} has no name on the left`);
    assert.ok(DRAWN[`/settings#${id}`], id);
  }
});

/** These were tabs inside a page, or had no icon, when the icons were chosen: one drawing each. */
const ONE = ["/calendar/details", "/photos/screenshots", "/photos/albums", "/photos/private", "/photos/review", "/plan/documents", "/settings/start", "/pc/activity", "/pc/storage", "/pc/bin", "/media", "/media/music", "/settings/wallpapers", "/settings/pc"];

test("no two icons are the same, and each main page has three to choose from", () => {
  const all = [...Object.values(DRAWN), ...Object.values(OTHERS).flat()].map((a) => [a.d, a.m, a.c, a.l].join("|"));
  assert.equal(new Set(all).size, all.length);
  for (const id of [...AREAS.map((a) => (DRAWN[a.id] ? a.id : a.id === "overview" ? "/" : `/${a.id}`)), ...PAGES.map((p) => p.href)]) assert.equal(OTHERS[id]?.length, ONE.includes(id) ? undefined : 2, id);
});

test("each icon has lines, one coloured detail, a move that exists and a colour", () => {
  const css = read("app.css");
  for (const [id, a] of [...Object.entries(DRAWN), ...Object.entries(OTHERS).flatMap(([id, l]) => l.map((a) => [id, a]))]) {
    assert.ok((a.d || a.m) && (a.c || a.l), id);
    const { part, frames } = moveOf(a.go);
    assert.ok(frames && (part === "a" || a[part] || (part === "c" && a.l)), `${id}: ${a.go}`);
    if (!["more", "tutorial"].includes(id)) assert.ok(css.includes(`--area-${areaOfIcon(id)}:`), id);
  }
  for (const [name, frames] of Object.entries(MOVES)) for (const f of frames) for (const k of Object.keys(f)) assert.ok(["transform", "opacity", "offset", "strokeDasharray", "strokeDashoffset"].includes(k), `${name} moves ${k}`);
});

test("an icon belongs to the area its address starts with", () => {
  assert.deepEqual(["/", "media", "/photos/albums", "/settings#look"].map(areaOfIcon), ["overview", "media", "photos", "settings"]);
});
