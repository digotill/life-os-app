// The rules of the page Updates (src/lib/updates/logic.ts). Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { linesOf, airs, airsShort, ago, siteOf, feedOf } from "../src/lib/updates/logic.ts";
import { pageDay, oldName, longDay, clockOf, timeIn, trim, stateOf, missing, blank, sizeOf, groups, lead, leftIn, spare, credit, daysLeft, ranges, daySays, stands, fit, skyOf, hoursLeft, wetRuns, points, curve, chartSays, daysLine, opens, newIn, oldSky, nowDegrees, canBeHere, waitsFor, notDone as canBeDone } from "../src/lib/updates/logic.ts";

const story = (id, topic = "sea", more = {}) => ({ id, line: `Line ${id}`, topic, url: "https://example.com", source: "The Sample Post", ...more });
const edition = (more = {}) => ({ ...blank("2026-12-22"), madeAt: "2026-12-22T07:02", minutes: 3, waiting: [], ...more });
const hour = (at, t, rain = 0) => ({ at, t, rain });

test("a page belongs to its day until five in the morning", () => {
  assert.equal(pageDay(new Date("2026-12-23T04:59:00")), "2026-12-22");
  assert.equal(pageDay(new Date("2026-12-23T05:00:00")), "2026-12-23");
  // The nights the clock changes in London, when a test runs there: 05:00 on the clock starts the day.
  const was = process.env.TZ;
  process.env.TZ = "Europe/London";
  assert.deepEqual(["2026-03-29T04:59", "2026-03-29T05:30", "2026-10-25T04:30", "2026-10-25T05:00"].map((t) => pageDay(new Date(t))), ["2026-03-28", "2026-03-29", "2026-10-24", "2026-10-25"]);
  if (was === undefined) delete process.env.TZ; else process.env.TZ = was;
  assert.equal(oldName("2026-12-22", new Date("2026-12-23T08:00:00")), "yesterday");
  assert.equal(oldName("2026-12-20", new Date("2026-12-23T08:00:00")), "Sunday 20 December");
  assert.equal(longDay("soon"), "soon");
});

test("a time is read in each form the engine may send", () => {
  assert.equal(clockOf("08:05"), "08:05");
  assert.equal(clockOf("2026-12-22T08:05"), "08:05");
  assert.equal(clockOf("2026-12-22T08:05:00Z", "America/Bahia"), "05:05");
  assert.equal(clockOf(""), "");
  assert.equal(timeIn("Nowhere/Town", new Date()), "", "an unknown zone does not break the page");
});

test("no story twice, none of a hidden topic, and never more than the limits", () => {
  const e = trim(edition({ one: story("a"), world: [story("a"), ..."bcdefgh"].map((s) => (typeof s === "string" ? story(s, s === "c" ? "trains" : "sea") : s)) }), ["trains"]);
  assert.deepEqual(e.world.map((s) => s.id), ["b", "d", "e", "f"]);
  assert.equal(trim(edition({ one: story("a") }), ["sea"]).one, undefined);
  assert.deepEqual(trim({ date: "2026-12-22" }).world, [], "a file with a part missing still opens");
  assert.deepEqual(trim(edition({ good: [{ id: "x" }], out: [], picture: { line: "" }, night: {} })).world, [], "so does one with the parts of an older version");
});

test("the next story takes the big place when Demo wants less of the big one, as in the engine", () => {
  const e = trim(edition({ one: story("a", "War"), world: [story("b"), story("c", "war"), ..."defgh"].map((s) => (typeof s === "string" ? story(s) : s)) }), ["War"]);
  assert.equal(e.one.id, "b");
  assert.deepEqual(e.world.map((s) => s.id), ["d", "e", "f", "g"]);
});

test("a quiet world leaves the big place to home", () => {
  const e = trim(edition({ brazil: [story("b1"), story("b2")], uk: [story("u1")] }));
  assert.deepEqual([e.one.id, e.brazil.map((s) => s.id), e.uk.map((s) => s.id)], ["b1", ["b2"], ["u1"]]);
  assert.equal(trim(edition({ uk: [story("u1")] })).one.id, "u1");
  assert.equal(trim(edition({ uk: [story("u1")], waiting: ["one", "world"] })).one, undefined, "the big one is still being chosen");
});

test("a page that was cut off halfway is asked for again", () => {
  const notDone = (p, n, d) => canBeDone(p, n, d, ["news", "ai"]), day = "2026-12-22", half = edition({ waiting: ["ai"] }), whole = edition(), old = edition({ date: "2026-12-21" });
  assert.deepEqual([notDone(undefined, null, day), notDone(null, null, day), notDone(old, null, day), notDone(half, null, day)], [true, true, true, true]);
  assert.deepEqual([notDone(whole, null, day), notDone(old, whole, day), notDone(old, half, day)], [false, false, true]);
});

test("an empty part is not there, one being made is", () => {
  const e = edition({ uk: [story("a")], waiting: ["World", "uk"], failed: ["ai", "uk"] });
  assert.deepEqual(["world", "brazil", "uk"].map((p) => stateOf(e, p)), ["wait", "", "full"]);
  assert.equal(missing(e), "Not here today: AI news.");
  assert.equal(missing(edition()), "");
  // the engine adds the sources that did not answer, also when their part still has something
  assert.equal(missing(edition({ failed: ["uk", "Sample Herald", "Example Science"] })), "Not here today: news from the UK. No answer from Sample Herald and Example Science.");
  assert.equal(stateOf(blank("2026-12-22"), "one"), "wait");
});

test("each topic is a card with all its stories, in his order", () => {
  const e = trim(edition({ one: story("o"), world: [story("w1"), story("w2")], brazil: [story("b1"), story("b2")], uk: [story("u1")], ai: [story("m1"), story("m2")], topics: [{ id: "anime", stories: [story("a1", ""), story("a2", "")] }, { id: "games", stories: [] }] }));
  const of = (on, x = e) => groups(x, on).map((g) => `${g.name}: ${g.picks.map((p) => p.s.id)}`);
  assert.deepEqual(of(["news", "ai", "anime", "games"]), ["News: o,w1,w2", "Brazil: b1,b2", "UK: u1", "AI: m1,m2", "Anime: a1,a2", "Games: "], "each country after the news");
  assert.deepEqual([of(["anime", "ai"]), of([])], [["Anime: a1,a2", "AI: m1,m2"], []]);
  assert.deepEqual(of(["news", "ai"], trim(e, ["sea"])), ["News: ", "Brazil: ", "UK: ", "AI: "], "less of this");
  assert.deepEqual(groups(e, ["news"])[0].picks.map((p) => p.by), ["The one thing today", "News", "News"]);
});

test("a card shows the biggest story he did not read, and how many wait", () => {
  const [g] = groups(trim(edition({ ai: [story("m1"), story("m2"), story("m3")] })), ["ai"]);
  assert.deepEqual([[], ["m1"], ["m1", "m2", "m3"]].map((r) => [lead(g, r).s.id, leftIn(g, r)]), [["m1", "3 stories"], ["m2", "2 more"], ["m1", "All read"]]);
  assert.deepEqual([lead({ ...g, picks: [] }, []), leftIn({ ...g, picks: [] }, []), leftIn({ ...g, picks: g.picks.slice(1, 2) }, [])], [undefined, "", "1 story"]);
});

test("the page says in a few words how it stands", () => {
  const now = new Date("2026-12-22T08:00:00"), say = (o) => stands({ on: true, page: edition(), day: "2026-12-22", now, late: false, making: false, all: false, ...o });
  assert.deepEqual([say({}), say({ page: undefined }), say({ all: true }), say({ making: true, all: true })], ["", "", "That is all for today.", "More is being made."]);
  assert.deepEqual([say({ page: null }), say({ page: null, late: true }), say({ on: false })], ["Your first page is being made. It takes a few minutes.", "It comes when there is internet.", "No topic is on."]);
  const old = edition({ date: "2026-12-21" });
  assert.deepEqual([say({ page: old }), say({ page: old, late: true })], ["From yesterday. Today's page is being made.", "From yesterday. Today's page comes when there is internet."]);
});

test("a model says how much of the card it takes, never that it runs", () => {
  assert.deepEqual(fit({ sizeGb: 12.44, fits: true }), { text: "12.4 of 16 GB, should fit", share: 12.4 / 16, ok: true });
  assert.deepEqual(fit({ sizeGb: 24, fits: false }), { text: "24 GB, too big for 16 GB", share: 1, ok: false });
  assert.equal(fit({ sizeGb: 9, fits: false }).text, "9 of 16 GB, not for your card");
  assert.deepEqual(fit({ sizeGb: 12.4, cardGb: 8, fits: false }), { text: "12.4 GB, too big for 8 GB", share: 1, ok: false });
  assert.equal(fit({ cloud: true, sizeGb: 9 }).share, undefined);
  assert.equal(fit({}), undefined);
});

test("the sky is known by word or by code", () => {
  assert.deepEqual(["0", "2", "3", "45", "61", "75", "81", "95"].map(skyOf), ["sun", "part", "cloud", "fog", "rain", "snow", "rain", "storm"]);
  assert.deepEqual(["clear", "clear-night", "partly cloudy", "light rain", "thunder", "?"].map(skyOf), ["sun", "moon", "part", "rain", "storm", "cloud"]);
});

test("the line starts now, and hours that are over are gone", () => {
  const hours = Array.from({ length: 24 }, (_, i) => hour(`2026-12-22T${String(i).padStart(2, "0")}:00`, i));
  const w = { zone: "Europe/London", hours };
  assert.deepEqual([hoursLeft(w, new Date("2026-12-22T09:40:00Z"))].map((l) => [l.length, l[0].t]), [[12, 9]]);
  assert.equal(hoursLeft(w, new Date("2026-12-23T09:00:00Z")).length, 0);
  assert.equal(hoursLeft({ zone: "Nowhere/Town", hours: [hour("09:00", 1)] }, new Date()).length, 1);
});

test("rain is marked as runs, and the chart can be heard", () => {
  const h = [["16:00", 6, 10], ["17:00", 5, 70], ["18:00", 5, 60], ["19:00", 4, 20], ["20:00", 4, 90]].map((x) => hour(...x));
  assert.deepEqual(wetRuns(h), [[1, 2], [4, 4]]);
  assert.equal(chartSays(h), "The next 5 hours: 4 to 6 degrees, rain from 17:00 to 18:00 and at 20:00.");
  assert.equal(chartSays([]), "");
});

test("the temperature line goes through every point and not past them", () => {
  const p = points([hour("", 3), hour("", 9), hour("", 9), hour("", 4)], 300, 60);
  assert.deepEqual([p[0][0], p[3][0]], [0, 300]);
  assert.ok(p.every(([, y]) => y >= 0 && y <= 60));
  const flat = points([hour("", 5), hour("", 6)], 100, 60);
  assert.ok(Math.abs(flat[0][1] - flat[1][1]) <= 10, "one degree is no mountain");
  const nums = curve(p).match(/-?[\d.]+/g).map(Number), ys = nums.filter((_, i) => i % 2);
  assert.ok(Math.min(...ys) >= Math.min(...p.map((q) => q[1])) - 0.1 && Math.max(...ys) <= Math.max(...p.map((q) => q[1])) + 0.1);
  assert.equal(curve([]), "");
  assert.equal(curve([[5, 5]]), "M5 5");
});

test("the days say today and tomorrow in the city's own day", () => {
  const days = [["2026-12-21", 1, 2], ["2026-12-22", 2.6, 9], ["2026-12-23", 1, 7]].map(([date, min, max]) => ({ date, min, max, icon: "" }));
  assert.equal(daysLine({ zone: "Europe/London", days }, new Date("2026-12-22T09:00:00Z")), "Today 3° to 9°, tomorrow 1° to 7°");
  assert.equal(daysLine({ zone: "Pacific/Auckland", days }, new Date("2026-12-22T20:00:00Z")), "Today 1° to 7°");
  assert.equal(daysLine({ zone: "", days: [] }, new Date()), "");
});

test("only a newer page waits behind the button, and only while an older one is read", () => {
  const p = (date) => blank(date);
  assert.ok(waitsFor(p("2026-12-22"), p("2026-12-23"), true));
  assert.ok(!waitsFor(p("2026-12-22"), p("2026-12-23"), false) && !waitsFor(null, p("2026-12-23"), true));
  assert.ok(!waitsFor(p("2026-12-23"), p("2026-12-23"), true), "more of the same page");
  assert.ok(!waitsFor(p("2026-12-23"), p("2026-12-22"), true), "no source answered, so yesterday's page is back");
});

test("a long sentence is set smaller", () => assert.deepEqual([40, 120, 300].map((n) => sizeOf("a".repeat(n))), ["xl", "l", "m"]));

test("the engine's own words for the sky all have a drawing", () => {
  const words = { clear: "sun", "clear-night": "moon", "some-cloud": "part", "some-cloud-night": "late", cloudy: "cloud", fog: "fog", drizzle: "rain", rain: "rain", snow: "snow", thunder: "storm" };
  for (const [word, sky] of Object.entries(words)) assert.equal(skyOf(word), sky, word);
});

test("a line of the app itself has nothing more to open", () => {
  assert.ok(opens(story("a")) && opens(story("a", "", {})) && opens(story("a", "sea", { url: "" })));
  assert.ok(!opens(story("a", "", { url: "" })));
});

test("what is new says since when, and never says new twice", () => {
  assert.deepEqual(newIn("New since Monday: they agree to a pause: ten days."), { mark: "New since Monday", text: "They agree to a pause: ten days." });
  assert.deepEqual(newIn("The plant closed at noon."), { mark: "New since you read it", text: "The plant closed at noon." });
});

test("weather from hours ago says so and shows the degrees of this hour", () => {
  const w = { zone: "Europe/London", now: 6, at: "2026-12-22T08:00:00+00:00", hours: [hour("2026-12-22T08:00", 6), hour("2026-12-22T14:00", 9), hour("2026-12-22T15:00", 8)] };
  const soon = new Date("2026-12-22T11:00:00Z"), later = new Date("2026-12-22T14:20:00Z");
  assert.equal(oldSky(w, soon), "");
  assert.equal(nowDegrees(w, soon), 6);
  assert.match(oldSky(w, later), /^This is from \d\d:\d\d\.$/);
  assert.equal(nowDegrees(w, later), 9);
  assert.match(oldSky(w, new Date("2026-12-23T12:00:00Z")), /^This is from yesterday, /);
  assert.equal(oldSky({ ...w, at: "" }, later), "");
});

test("I am here now is offered only where the engine follows it", () => {
  const at = (zone, here = false) => ({ zone, here }), first = at("Europe/London", true);
  assert.ok(canBeHere(at("Europe/London"), first));
  assert.ok(!canBeHere(at("Europe/Lisbon"), first) && !canBeHere(at("America/Bahia"), first), "another zone");
  assert.ok(!canBeHere(first, first) && !canBeHere(at("Europe/London"), at("Europe/London")) && !canBeHere(first, undefined), "here already, or nobody is here");
});

test("a story whose picture is lost has a drawn view, and a photo says who made it", () => {
  assert.equal(spare("b1"), spare("b1"));
  for (const id of ["a", "b", "c"]) readFileSync(new URL(`../static${spare(id)}`, import.meta.url));
  assert.equal(credit({ what: "The coast at Merrow", by: "Sam Ple", licence: "CC BY 4.0", url: "" }), "Photo: The coast at Merrow, by Sam Ple (CC BY 4.0)");
  assert.equal(credit({ what: "A lake", by: "", licence: "", url: "" }), "Photo: A lake");
});

test("the next days are bars on one scale, and yesterday is gone", () => {
  const day = (date, min, max, rain) => ({ date, min, max, icon: "rain", rain }), days = [day("2026-12-21", 0, 30), day("2026-12-22", 2, 12, 80), day("2026-12-23", 7, 7)];
  const left = daysLeft({ name: "x", zone: "Europe/London", days }, new Date("2026-12-22T10:00:00Z"));
  assert.deepEqual(left.map((d) => d.date), ["2026-12-22", "2026-12-23"]);
  assert.deepEqual(ranges(left), [{ top: 0, size: 1 }, { top: 0.5, size: 0.08 }]);
  assert.ok(ranges([day("a", 5, 6)])[0].size < 0.2, "a day that is the same all through is no full bar");
  assert.equal(daySays(left[0]), "Tuesday: rain, 2 to 12 degrees, chance of rain 80%");
  assert.doesNotMatch(daySays(left[1]), /%/, "an older answer has no chance of rain");
});

test("the lines of his websites show only while he follows one", () => {
  const e = edition({ feeds: [{ title: "B" }] });
  assert.deepEqual([linesOf(e, ["x"]).length, linesOf(e, []).length, linesOf(edition(), ["x"]).length], [1, 0, 0], "a page of an older version has none");
});

test("an episode says when it comes, or since when it is out", () => {
  const a = { episode: "5", at: "2026-12-22T16:30:00Z" };
  assert.equal(airs(a, new Date("2026-12-22T10:00:00Z"), "Europe/London"), "Episode 5 at 16:30");
  assert.equal(airs(a, new Date("2026-12-22T17:00:00Z"), "America/New_York"), "Episode 5, out since 11:30");
  assert.deepEqual(["10", "17"].map((h) => airsShort(a, new Date(`2026-12-22T${h}:00:00Z`), "Europe/London")), ["16:30, ep. 5", "Out, ep. 5"]);
  assert.equal(airs({ episode: "1 to 7", at: "" }, new Date()), "Episodes 1 to 7");
});

test("a line of a feed says how old it is", () => {
  const now = new Date("2026-12-22T15:00:00"), at = (t) => ago(new Date(t).toISOString(), now);
  assert.deepEqual([at("2026-12-22T14:59:30"), at("2026-12-22T14:40:00"), at("2026-12-22T01:00:00"), at("2026-12-21T09:00:00"), at("2026-12-20T09:00:00"), ago("", now)], ["now", "20 min ago", "14 h ago", "yesterday", "Sunday 20 December", ""]);
});

test("the address of a feed is made whole, and a wrong one says why", () => {
  assert.equal(feedOf(" example.com/feed ", []).url, "https://example.com/feed");
  assert.equal(feedOf("http://example.com/feed", []).url, "https://example.com/feed");
  assert.equal(feedOf("feed://example.com/rss", []).url, "https://example.com/rss");
  for (const bad of ["", "hello", "javascript:alert(1)", "file:///c:/x", "https://a.example:8080/x"]) assert.match(feedOf(bad, []).wrong, /not an address/, bad);
  assert.match(feedOf("example.com/feed", ["https://example.com/feed"]).wrong, /already/);
  assert.match(feedOf("example.com/feed", Array(20).fill("x")).wrong, /most/);
  assert.equal(siteOf("https://www.example.com/a"), "example.com");
});
