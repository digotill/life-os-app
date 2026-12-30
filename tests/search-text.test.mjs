// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { routesOf, pageText, split, readable, around, addressOf } from "../src/lib/search-text.ts";

test("page files map to routes", () => {
  assert.deepEqual(routesOf("/src/routes/+page.svelte"), ["/"]);
  assert.deepEqual(routesOf("/src/routes/plan/goals/+page.svelte"), ["/plan/goals"]);
  assert.deepEqual(routesOf("/src/routes/calendar/[view=view]/+page.svelte"), ["/calendar/day", "/calendar/week", "/calendar/month", "/calendar/year", "/calendar/details"]);
  assert.deepEqual(routesOf("/src/routes/photos/[[view=albums]]/+page.svelte"), ["/photos", "/photos/screenshots", "/photos/albums", "/photos/review"]);
  assert.deepEqual(routesOf("/src/routes/x/[id]/+page.svelte"), []);
  assert.deepEqual(routesOf("/src/lib/settings/Capture.svelte"), ["/pc/settings"]);
});

test("page text keeps what a person reads", () => {
  const src = `<script lang="ts">let a = "secret";</script>
<p class="page-sub">Everything still open from todo.md &amp; your goals, in one place.</p>
<button onclick={() => (n > 1 ? go() : stop())}>Add <b>step</b></button>
{#if open}
<span>{count} left</span>
{/if}
<style>.x { color: red }</style>`;
  assert.deepEqual(pageText(`<Tile\n  title={a}\n  note={b}\n  label="Read" />\n<p>Read more</p>`), ["Read more"]); // a tag over several lines
  assert.deepEqual(pageText(src), ["Everything still open from todo.md & your goals, in one place.", "Add step", "left"]);
  assert.deepEqual(pageText(`<Row label="Sounds" help="Ticks and the timer.">\n<Switch label="Sounds" on={x} />\n</Row>`), ["Sounds: Ticks and the timer."]); // a setting
  assert.deepEqual(pageText(`<p>Nothing due {day}. <a href="/x">Set a date</a>.</p>`), ["Nothing due. Set a date."]); // no gap before the dot
});

test("split marks every match", () => {
  assert.deepEqual(split("Buy shoes, SHOES", " shoes "), [
    { t: "Buy ", hit: false }, { t: "shoes", hit: true }, { t: ", ", hit: false }, { t: "SHOES", hit: true },
  ]);
  assert.deepEqual(split("abc", ""), [{ t: "abc", hit: false }]);
});

test("a letter that grows in lower case does not shift the marks", () => {
  assert.deepEqual(split("İİ tea now", "tea"), [{ t: "İİ ", hit: false }, { t: "tea", hit: true }, { t: " now", hit: false }]);
});

test("a hit reads like its page and shows its match", () => {
  assert.equal(readable("  - [x] Buy **red** shoes"), "Buy red shoes");
  assert.equal(readable("## Steps"), "Steps");
  assert.equal(readable("-5 degrees"), "-5 degrees");
  assert.equal(around("Buy shoes", "shoes"), "Buy shoes");
  assert.equal(around("Ask about the garden chairs and the shoes for Leo", "shoes"), "\u2026chairs and the shoes for Leo");
  assert.equal(around("x".repeat(60) + "shoes", "shoes").indexOf("shoes"), 19);
});

test("a hit opens the thing it is from", () => {
  assert.equal(addressOf("/travel", "trips/Rome 2.md", "- [ ] a"), "/travel?trip=trips%2FRome%202.md");
  assert.equal(addressOf("/travel", "trips/archive/Rome.md", "- [ ] a"), "/travel");
  assert.equal(addressOf("/plan/projects", "projects/archive/P.md", "a"), "/plan/projects?project=projects%2Farchive%2FP.md");
  assert.equal(addressOf("/plan/todo", "todo.md", "- [x] a"), "/plan/todo?tab=done");
  assert.equal(addressOf("/plan/todo", "todo.md", "- [ ] a"), "/plan/todo?tab=open");
  assert.equal(addressOf("/notes", "notes/Wi-Fi.md", "a"), "/notes?note=Wi-Fi");
  assert.equal(addressOf("/journal", "journal/2026-12-19.md", "a"), "/journal?day=2026-12-19");
  assert.equal(addressOf("/notes/lists", "lists/Films.md", "a"), "/notes/lists?list=lists%2FFilms.md");
  assert.equal(addressOf("/notes", "notes/archive/Old.md", "a"), "/notes?away=notes%2Farchive%2FOld.md");
  assert.equal(addressOf("/media/watch", "media/watch.md", "a"), "/media/watch");
  assert.equal(addressOf("/notes/?note=Wi-Fi", "notes/Wi-Fi.md", "a"), "/notes/?note=Wi-Fi", "named by search.rs already");
});

test("an accent does not hide a match, and the mark stands on the letters of the text", () => {
  assert.deepEqual(split("The Café opens", "cafe"), [{ t: "The ", hit: false }, { t: "Café", hit: true }, { t: " opens", hit: false }]);
  assert.deepEqual(split("Cafe", "CAFÉ"), [{ t: "Cafe", hit: true }]);
});

test("Search reads each part of Settings that stands in a file of its own", async () => {
  const { PARTS, routesOf } = await import("../src/lib/search-text.ts"), { readFileSync } = await import("node:fs"), read = (f) => readFileSync(new URL(`..${f}`, import.meta.url), "utf8");
  const [, names] = /settings\/\{([\w,]+)\}\.svelte/.exec(read("/src/lib/shell/Search.svelte"));
  assert.deepEqual(names.split(",").map((n) => `/src/lib/settings/${n}.svelte`).sort(), Object.keys(PARTS).sort());
  assert.deepEqual(routesOf("/src/lib/settings/Backup.svelte"), ["/settings#s-data"]);
  for (const f of Object.keys(PARTS)) assert.ok(pageText(read(f)).length, f);
});
