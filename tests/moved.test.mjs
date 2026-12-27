// Every address of before the 12 names still leads to its page, and what the app kept under the old ones is found again.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { MOVED, hiddenNow, nowAt, tabsNow } from "../src/lib/moved.ts";
import { AREAS, PAGES, SWITCHES, areaOf, leadsTo, startOf, subIndex, titleOf } from "../src/lib/nav.ts";
import { hiddenAfter, hiddenNames, isOff, visibleAreas } from "../src/lib/prefs-logic.ts";
import { routesOf } from "../src/lib/search-text.ts";

const files = fs.readdirSync(new URL("../src/routes", import.meta.url), { recursive: true }).map((f) => "/src/routes/" + String(f).replaceAll("\\", "/")).filter((f) => f.endsWith("+page.svelte"));
const routes = new Set(files.flatMap(routesOf));
const hrefs = PAGES.map((p) => p.href);
const pageOf = (href) => href.split("#")[0]; // "/plan#goals" is a place on /plan

test("a name leads to the page it was left on, then to the tab of the last time, then to its first", () => {
  const plan = AREAS.find((a) => a.id === "plan"), none = () => false, off = (p) => p === "/plan/travel";
  assert.equal(leadsTo(plan, "/plan/vision", "/plan/travel", none), "/plan/vision", "a page with no tab too");
  assert.equal(leadsTo(plan, undefined, "/plan/travel", none), "/plan/travel");
  assert.equal(leadsTo(plan, "/plan/travel", "/plan/travel", off), startOf(plan), "hidden by now");
  assert.equal(leadsTo(plan, "/money", "/plan/vision", none), startOf(plan), "neither another name's page nor one that is no tab");
  assert.equal(leadsTo(AREAS.find((a) => a.id === "calendar"), undefined, "/calendar/month", none), "/calendar/month");
});

test("the menu has its 12 names, and each tab has a page", () => {
  assert.deepEqual(AREAS.map((a) => a.label), ["Overview", "Calendar", "Plan", "Media", "Photos", "Notes", "Wellbeing", "Money", "Learning", "Jarvis", "PC", "Settings"]);
  assert.deepEqual(AREAS.filter((a) => a.gap).map((a) => a.id), ["media", "wellbeing", "jarvis"]);
  assert.deepEqual(["overview", "photos", "notes"].map((id) => AREAS.find((a) => a.id === id).subs.map((s) => s.label).join()), ["Overview,Updates", "Photos,Review,People,Screenshots,Clips,Albums", "Notes,Lists,Journal,Sunday reset"]);
  for (const a of AREAS) for (const s of a.subs) { assert.ok(routes.has(s.href), s.href); assert.equal(areaOf(s.href)?.id, a.id, s.href); assert.equal(a.subs[subIndex(a, s.href)].href, s.href); }
  assert.equal(startOf(AREAS.find((a) => a.id === "calendar")), "/calendar/week");
  assert.equal(startOf(AREAS[0]), "/");
  assert.ok(SWITCHES.includes("calendar") && !SWITCHES.some((s) => s.startsWith("/calendar/")), "the calendar is one page: it can be hidden, its views cannot");
});

test("no page takes an old address before it is sent on", () => {
  for (const f of files) assert.ok(!/\[\w+\]/.test(f), `${f} takes every word: name the words it knows in src/params`);
});

test("each of the 35 pages of before leads to a page, by a tab or from Search", () => {
  const before = ["/", "/updates", "/calendar/today", "/calendar/day", "/calendar/week", "/calendar/month", "/calendar/year", "/goals/steps", "/goals/habits", "/goals/vision", "/productivity/todo", "/productivity/focus", "/productivity/projects",
    "/wellbeing/fitness", "/wellbeing/self-care", "/wellbeing/meals", "/home/cleaning", "/home/closet", "/home/money", "/life/travel", "/life/people", "/life/learning", "/media/watch", "/media/read", "/media/games", "/media/clips", "/media/photos",
    "/mind/journal", "/mind/notes", "/mind/jarvis", "/pc/capture", "/pc/startup", "/pc/updates", "/pc/apps", "/pc/playtime"];
  assert.equal(before.length, 35);
  for (const p of [...before, "/wellbeing", "/life/papers", "/notes/papers", "/wellbeing/health", "/wellbeing/health/doctor", "/settings", "/start"]) { assert.ok([nowAt(p), pageOf(nowAt(p))].some((h) => hrefs.includes(h)), `${p} is lost`); assert.ok(routes.has(pageOf(nowAt(p))), p); }
  assert.equal(nowAt("/calendar/today"), "/", "Today is part of Overview");
  assert.equal(new Set(before.map(nowAt)).size, 32, "more old pages on one address"); // App updates is a line on Apps, the time played a part of Games
  assert.equal(nowAt("/pc/playtime"), "/media/games");
  assert.equal(nowAt("/pc/startup?app=Paint"), "/pc/apps?app=Paint#start-up");
});

test("an old address goes straight to a page that stands, with its mark", () => {
  for (const [old, now] of Object.entries(MOVED)) {
    assert.ok(routes.has(pageOf(now)), `${old} goes to ${now}`);
    assert.ok(!(pageOf(now) in MOVED), `${old} goes on from ${now}`);
    assert.ok(!routes.has(old), `${old} has a page of its own`);
  }
  assert.equal(nowAt("/mind/notes?note=Gift%20ideas"), "/notes?note=Gift%20ideas");
  assert.equal(nowAt("/mind/notes/?note=Gift%20ideas"), "/notes?note=Gift%20ideas");
  assert.equal(nowAt("/media/watch"), "/media/watch");
  assert.equal(nowAt("/plan/todo"), "/plan");
  assert.equal(nowAt("/life/people?person=Mum%20Ann"), "/people?person=Mum%20Ann", "People is a page again");
  assert.equal(nowAt("/plan/goals?goal=goals%2FRun.md"), "/plan?goal=goals%2FRun.md#goals");
  assert.equal(nowAt("/productivity/work/?project=work%2FUX.md"), "/plan?project=work%2FUX.md#projects");
  assert.equal(nowAt("https://example.com/start"), "https://example.com/start");
});

test("a page that was hidden stays hidden, and Overview always shows", () => {
  const now = (l) => hiddenNow(l, SWITCHES);
  assert.deepEqual(now(["/life/people", "/people", "/home/money", "/goals/steps"]), ["/people", "/money"], "goals are a part of Plan, so they have no switch");
  assert.deepEqual(now(["productivity"]), ["/plan", "/plan/focus"]);
  for (const p of ["/plan", "/plan#goals", "/plan/vision", "/plan/todo"]) assert.ok(isOff(AREAS, ["/plan"], p), p);
  assert.deepEqual(now(["/media/clips"]), ["/photos/clips", "/photos/screenshots"]);
  // Updates, People and Journal were names of their own: hidden then, their tabs are hidden now, and nothing beside them.
  const tabsOf = (id, off) => visibleAreas(AREAS, off).find((a) => a.id === id).subs.map((s) => s.href);
  const old = now(["updates", "people", "journal"]);
  assert.deepEqual(old, ["/updates", "/people", "/journal", "/journal/reset"]);
  assert.deepEqual([tabsOf("overview", old), tabsOf("photos", old).includes("/people"), tabsOf("notes", old)], [["/"], false, ["/notes", "/notes/lists"]]);
  assert.deepEqual(hiddenNames(AREAS, old).map((h) => h.label), ["Overview, Updates", "Photos, People", "Notes, Journal", "Notes, Sunday reset"], "each has its line to come back");
  assert.deepEqual(hiddenAfter(AREAS, old, "/people", false), ["/updates", "/journal", "/journal/reset"]);
  assert.deepEqual(now(["notes", "photos"]), ["notes", "photos"], "hidden whole, they stay so at the next start");
  assert.deepEqual(now(["mind"]), ["notes", "jarvis"]);
  assert.ok(!SWITCHES.includes("/") && !SWITCHES.includes("overview"));
  assert.deepEqual(now(["/wellbeing/closet", "/home/closet"]), [], "the clothes are in Shopping, and Shopping was not hidden");
  assert.deepEqual(now(["/pc/updates", "/pc/startup", "/pc/capture"]), []); // parts of a page now: Apps and Settings show
  assert.deepEqual(now(["travel", "/wellbeing/fitness"]), ["/plan/travel", "/fitness"], "a name that is a tab now, and a tab that was a name for a while");
  assert.deepEqual(now(["/wellbeing", "/wellbeing/health", "/notes/papers", "/life/papers"]), [], "a page that went hides nothing else");
  const hidden = now(["home", "/mind/jarvis"]);
  assert.deepEqual(now(["fitness", "shopping"]), ["/fitness", "/shopping"]);
  assert.deepEqual(now(["money"]), ["/money"], "Shopping was not the one hidden");
  assert.ok(!now(["wellbeing"]).includes("/fitness"));
  for (const p of ["/wellbeing/cleaning", "/money", "/jarvis"]) assert.ok(isOff(AREAS, hidden, p), p);
  for (const p of ["/", "/overview/habits", "/wellbeing/meals", "/shopping", "/shopping/have", "/settings", "/calendar/details"]) assert.ok(!isOff(AREAS, hidden, p), p);
  assert.deepEqual(visibleAreas(AREAS, hidden).find((a) => a.id === "money").subs.map((s) => s.href), ["/shopping"]);
  assert.deepEqual(now(hidden), hidden, "a second start changes nothing");
});

test("a name is hidden whole, and comes back whole", () => {
  for (const id of ["money", "wellbeing", "photos", "calendar", "learning"]) {
    const off = hiddenAfter(AREAS, ["/notes/lists"], id, true);
    assert.ok(!visibleAreas(AREAS, off).some((a) => a.id === id), id);
    assert.deepEqual(hiddenNow(off, SWITCHES), off, `${id}: kept over a start`);
    assert.deepEqual(hiddenAfter(AREAS, off, id, false), ["/notes/lists"], id);
  }
  assert.ok(isOff(AREAS, hiddenAfter(AREAS, [], "money", true), "/shopping/have"));
});

test("the hidden pages have their names: a whole name once, else each tab", () => {
  const off = hiddenAfter(AREAS, ["learning", "/notes/lists"], "money", true);
  assert.deepEqual(hiddenNames(AREAS, off), [{ what: "/notes/lists", label: "Notes, Lists" }, { what: "money", label: "Money" }, { what: "learning", label: "Learning" }]);
  assert.deepEqual(hiddenNames(AREAS, []), []);
});

test("the tabs say where a page stands, not its address", () => {
  assert.deepEqual(["/shopping", "/shopping/have", "/fitness", "/plan/vision", "/overview/habits", "/settings/start", "/gone"].map((p) => areaOf(p)?.id), ["money", "money", "wellbeing", "plan", "overview", "settings", undefined]);
});

test("the tab that was open is kept, but the Calendar opens on the week", () => {
  const kept = tabsNow({ wellbeing: "/wellbeing/fitness", home: "/home/cleaning", goals: "/goals/vision", media: "/media/read", calendar: "/calendar/today", mind: "/mind/notes/lists", x: "/gone" }, (p) => areaOf(p)?.id);
  assert.equal(kept.media, "/media/read"); assert.equal(kept.plan, "/plan/vision"); assert.equal(kept.notes, "/notes/lists"); assert.equal(kept.calendar, undefined); assert.equal(kept.wellbeing, "/fitness");
  assert.equal(startOf(AREAS.find((a) => a.id === "wellbeing")), "/wellbeing/self-care");
});

test("a page says its name, also one that is no tab", () => {
  assert.deepEqual(["/notes/lists", "/overview/habits", "/calendar/week"].map(titleOf), ["Lists · Life OS", "Habits · Life OS", "Week · Life OS"]);
});

test("a link to a part of Settings that has moved leads to its new tab", () => {
  assert.deepEqual(["/settings#s-look", "/settings#s-capture", "/settings#s-pill", "/settings#s-start", "/settings#s-data", "/settings/capture"].map(nowAt),
    ["/settings/wallpapers", "/settings/pc#s-capture", "/settings/pc#s-pill", "/settings/pc#s-start", "/settings#s-data", "/settings/pc"]);
});

test("the key, the folders and the switches that left Settings are found on the page of Jarvis, and a hidden Make hides nothing", () => {
  const moved = ["s-jarvis", "s-key", "s-make", "s-shopping"].map((id) => nowAt(`/settings#${id}`));
  assert.deepEqual(moved, ["/jarvis#s-key", "/jarvis#s-key", "/jarvis#s-make", "/jarvis#s-shopping"]);
  assert.equal(nowAt("/settings#s-data"), "/settings#s-data");
  assert.equal(nowAt("/jarvis/make?tool=Tea%20timer"), "/jarvis?tool=Tea%20timer");
  assert.deepEqual(hiddenNow(["/jarvis/make"], SWITCHES), []);
});
