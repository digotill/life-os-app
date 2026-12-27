// Every page and every card has a sentence for the tutorial, and the tutorial can only look. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { parse } from "svelte/compiler";
import { PAGES } from "../src/lib/nav.ts";
import { SAY } from "../src/lib/tutorial/pages.ts";
import { inOrder, nextPage, placeFrom } from "../src/lib/tutorial/logic.ts";
import { routesOf } from "../src/lib/search-text.ts";

const SRC = path.join(import.meta.dirname, "../src");
const read = (f) => fs.readFileSync(path.join(SRC, f), "utf8");

// Cards that need no sentence, with the reason.
const FREE = {
  "lib/ui/Skeleton.svelte": "the grey shape of a card that still loads",
  "lib/media/Player.svelte": "over the page, only while a film plays",
  "lib/media/Reader.svelte": "over the page, only while a book is open",
  "lib/media/Trailer.svelte": "over the page, only while a trailer plays",
  "lib/media/TitlePage.svelte": "over the page, only while a title is open",
  "lib/media/Time.svelte": "over the page, only while the time played is open",
  "lib/media/CoverPicker.svelte": "over the page, to pick one picture",
  "lib/media/AddBox.svelte": "over the page, only while something is added",
  "lib/media/MusicBox.svelte": "over the page, only while a link or a station is added",
  "lib/media/PostBox.svelte": "over the page, to post one clip",
  "lib/media/PhotoPick.svelte": "over the page, to pick one photo",
  "lib/money/Statement.svelte": "over the page, only while a statement is read in",
  "lib/mind/Sheet.svelte": "over the page, only while a note or a list is open",
  "lib/wellbeing/RecipeSheet.svelte": "over the page, only while a recipe is open",
  "lib/overview/Morning.svelte": "over the page, once in the morning",
  "lib/link/Notice.svelte": "says that something failed, and is gone after that",
};

/** Reads a page and all parts it uses. `cards` are the cards without a sentence, `says` every sentence. */
function look(file, inside = false, out = { cards: [], says: [], odd: [] }, done = new Set()) {
  if (file in FREE || done.has(file + inside)) return out;
  done.add(file + inside);
  const src = read(file), ast = parse(src, { modern: true });
  const parts = Object.fromEntries([...src.matchAll(/import (\w+)[^;\n]* from "([^"]+\.svelte)"/g)].map((m) => [m[1], m[2].startsWith("$lib/") ? m[2].replace("$lib/", "lib/") : path.posix.join(path.posix.dirname(file), m[2])]));
  const at = (n) => `${file}:${src.slice(0, n.start).split("\n").length}`;

  // Fixed text, or a choice between fixed texts: nothing a page holds can get in.
  const texts = (n, e) => {
    if (e.type === "Text") return [e.data];
    if (e.type === "ExpressionTag") return texts(n, e.expression);
    if (e.type === "Literal" && typeof e.value === "string") return [e.value];
    if (e.type === "ConditionalExpression") return [...texts(n, e.consequent), ...texts(n, e.alternate)];
    if (!(e.type === "Identifier" && ["tell", "undefined"].includes(e.name))) out.odd.push(at(n)); // the prop of Shelf, read where it is given
    return [];
  };
  const kids = (n) => Object.entries(n).filter(([k]) => !["metadata", "attributes"].includes(k)).flatMap(([, v]) => (Array.isArray(v) ? v : [v])).filter((v) => v && typeof v === "object");
  const walk = (n, inside) => {
    const attr = (name) => n.attributes?.find((a) => a.type === "Attribute" && a.name === name);
    for (const a of ["data-tell", "data-real", "tell"].map(attr)) if (a) for (const s of [a.value].flat().flatMap((v) => texts(n, v))) if (s) out.says.push([at(n), s]);
    if (n.type === "RegularElement") {
      const words = [attr("class")?.value ?? []].flat().map((v) => v.data ?? src.slice(v.start, v.end)).join("").split(/[^\w-]+/);
      const card = ["card", "stat", "panel"].some((c) => words.includes(c));
      const inner = n.fragment.nodes.filter((k) => !(k.type === "Text" && !k.data.trim()) && k.type !== "Comment");
      const waits = inner.length > 0 && inner.every((k) => k.type === "Component" && k.name === "Skeleton");
      if (card && !inside && !attr("data-tell") && !waits) out.cards.push(at(n));
      inside ||= !!attr("data-tell");
    }
    if (n.type === "Component") {
      if (n.name === "Shelf" && !inside && !attr("tell")) out.cards.push(at(n));
      inside ||= !!attr("tell");
      if (parts[n.name]) look(parts[n.name], inside, out, done);
    }
    for (const k of kids(n)) walk(k, inside);
  };
  walk(ast.fragment, inside);
  return out;
}

const files = fs.readdirSync(path.join(SRC, "routes"), { recursive: true }).map((f) => "routes/" + f.replaceAll("\\", "/")).filter((f) => f.endsWith("+page.svelte"));
const inTour = PAGES.filter((p) => !p.shut && !p.part).map((p) => p.href);
const pages = files.map((f) => [f, routesOf("/src/" + f).filter((r) => inTour.includes(r))]).filter(([, r]) => r.length);
const bars = look("routes/+layout.svelte");

test("every page has its own sentence", () => {
  assert.deepEqual(Object.keys(SAY).sort(), [...inTour].sort());
  assert.deepEqual(pages.flatMap(([, r]) => r).sort(), [...inTour].sort(), "every page's file was read");
});

test("every card has a sentence", () => {
  assert.deepEqual([...new Set(pages.flatMap(([f]) => look(f).cards))], [], "put data-tell on these cards: what it does, 12 words at most");
  for (const [f] of pages) assert.ok(look(f).says.length, `${f} has no card to point at`);
  for (const f of Object.keys(FREE)) assert.ok(fs.existsSync(path.join(SRC, f)), `${f} is gone, take it off the list`);
});

test("a sentence is short, simple and fixed", () => {
  const all = [...Object.entries(SAY), ...bars.says, ...pages.flatMap(([f]) => look(f).says)];
  assert.ok(all.length > 230, `only ${all.length} sentences found`);
  assert.deepEqual([...new Set([...bars.odd, ...pages.flatMap(([f]) => look(f).odd)])], [], "fixed text only, never what a card holds");
  const bad = all.filter(([, s]) => s.split(/\s+/).length > 12 || !/^[A-Z][^.!?(){}[\]]*\.$/.test(s));
  assert.deepEqual([...new Set(bad.map(([at, s]) => `${at} ${s}`))], []);
});

test("the tutorial only looks", () => {
  const code = fs.readdirSync(path.join(SRC, "lib/tutorial")).map((f) => read("lib/tutorial/" + f)).join("\n");
  assert.doesNotMatch(code, /@tauri-apps|invoke|fetch\(|setPref|\.click\(|innerText|textContent|innerHTML|\?\w+=/);
  assert.deepEqual([...code.matchAll(/localStorage\.setItem\((\w+)/g)].map((m) => m[1]), ["KEY"], "it keeps its own place and nothing else");
});

test("Settings, Start and Search start it", () => {
  for (const f of ["routes/settings/+page.svelte", "routes/settings/start/+page.svelte", "lib/shell/Search.svelte"]) assert.match(read(f), /startTutorial/, f);
  assert.match(read("lib/shell/Search.svelte"), /"start tutorial", "tutorial", "tour", "help"/);
});

test("a page that is a tab of another page comes right after it", () => {
  const order = inOrder(PAGES).map((p) => p.href);
  assert.equal(order.length, PAGES.length);
  assert.equal(order[0], "/");
  const at = order.indexOf("/settings");
  assert.deepEqual(order.slice(at, at + 4), ["/settings", "/settings/wallpapers", "/settings/pc", "/settings/start"]);
  for (const [tab, page] of [["/notes/lists", "/notes"], ["/journal/reset", "/journal"], ["/photos/review", "/photos"]]) assert.equal(order.indexOf(tab), order.indexOf(page) + 1, tab);
});

test("the next page is one that is not done, from the top again at the end", () => {
  const p = ["/", "/a", "/b", "/c"];
  assert.equal(nextPage(p, "/", []), "/a");
  assert.equal(nextPage(p, "/a", ["/b"]), "/c");
  assert.equal(nextPage(p, "/c", ["/"]), "/a");
  assert.equal(nextPage(p, "/c", ["/", "/a", "/b"]), "");
  assert.equal(nextPage(p, "", []), "/");
});

test("the kept place is read with care", () => {
  const p = ["/", "/a", "/b"], none = { page: "", say: "", seen: [], skipped: [] };
  for (const raw of [null, "", "{broken", "[]", "null", '{"page":"/gone","say":"x","seen":3}']) assert.deepEqual(placeFrom(raw, p), none, String(raw));
  assert.deepEqual(placeFrom('{"page":"/a","say":"One.","seen":["/","/gone"],"skipped":["/b"]}', p), { page: "/a", say: "One.", seen: ["/"], skipped: ["/b"] });
});
