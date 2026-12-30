// Run: npm test. The zip is built here by hand, so the parser is checked against real bytes.
import { test } from "node:test";
import assert from "node:assert/strict";
import { deflateRawSync } from "node:zlib";
import { openZip, pageEntries, extract } from "../src/lib/media/zip.ts";
import { isTall, kept, near, pageUnder } from "../src/lib/media/strip-logic.ts";
import { SHOPS, capturesOf, gamesWithTime, lastDay, listed, shortHours, sinceWords, weekBars, withUsed } from "../src/lib/media/games-logic.ts";
import { counted, begunFirst, begunNow, offAt, hours, nearEnd, skipEnd, resumeAt, clock, bytes, resumeIndex, newestIndex, startPage, clipDate, sortClips, sortOf, ytLink, span, tonight, stretch, swipeEnd, openedLast, patched } from "../src/lib/media/lib-logic.ts";
import { sponsorAt } from "../src/lib/media/lib-logic.ts";

function zip(files, comment = "") {
  const parts = [], dir = [];
  let at = 0;
  for (const [name, data, stored] of files) {
    const n = Buffer.from(name), body = stored ? Buffer.from(data) : deflateRawSync(Buffer.from(data));
    const h = Buffer.alloc(30); h.writeUInt32LE(0x04034b50, 0); h.writeUInt16LE(stored ? 0 : 8, 8); h.writeUInt32LE(body.length, 18); h.writeUInt32LE(data.length, 22); h.writeUInt16LE(n.length, 26); h.writeUInt16LE(3, 28);
    parts.push(h, n, Buffer.from("xyz"), body);
    const c = Buffer.alloc(46); c.writeUInt32LE(0x02014b50, 0); c.writeUInt16LE(stored ? 0 : 8, 10); c.writeUInt32LE(body.length, 20); c.writeUInt32LE(data.length, 24); c.writeUInt16LE(n.length, 28); c.writeUInt32LE(at, 42);
    dir.push(c, n);
    at += 30 + n.length + 3 + body.length;
  }
  const cd = Buffer.concat(dir), end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0); end.writeUInt16LE(files.length, 10); end.writeUInt32LE(cd.length, 12); end.writeUInt32LE(at, 16); end.writeUInt16LE(comment.length, 20);
  return Buffer.concat([...parts, cd, end, Buffer.from(comment)]);
}

test("reads stored and deflated entries and sorts pages naturally", async () => {
  const text = "page ten ".repeat(50);
  const buf = zip([["10.png", text], ["2.png", "two", true], ["__MACOSX/2.png", "x", true], ["notes.txt", "n", true], ["dir/", "", true], ["1.JPG", "one"]], "a comment");
  const read = async (a, b) => new Uint8Array(buf.subarray(a, b));
  const pages = pageEntries(await openZip(buf.length, read));
  assert.deepEqual(pages.map((e) => e.name), ["1.JPG", "2.png", "10.png"]);
  assert.equal(new TextDecoder().decode(await extract(pages[2], read)), text);
  assert.equal(new TextDecoder().decode(await extract(pages[1], read)), "two");
  assert.equal(new TextDecoder().decode(await extract(pages[0], read)), "one");
});

test("refuses a file that is not a zip", async () => {
  const buf = Buffer.from("not a zip at all, just text");
  await assert.rejects(openZip(buf.length, async (a, b) => new Uint8Array(buf.subarray(a, b))), /Not a zip/);
});

test("progress rules", () => {
  assert.ok(nearEnd(91, 100) && !nearEnd(85, 100) && !nearEnd(5, 0));
  assert.ok(skipEnd(80, 100) && !skipEnd(70, 100) && !skipEnd(5, 0));
  assert.equal(resumeAt(undefined), 0);
  assert.equal(resumeAt({ rel: "a", pos: 300, done: false }), 300);
  assert.equal(resumeAt({ rel: "a", pos: 300, done: true }, 1000), 300, "seen again and left in the middle");
  assert.equal(resumeAt({ rel: "a", pos: 950, done: true }, 1000), 0, "left in the credits");
  assert.equal(resumeAt({ rel: "a", pos: 3, done: false }), 0);
  assert.equal(startPage({ rel: "a", pos: 4, done: false }, 10), 3);
  assert.equal(startPage({ rel: "a", pos: 40, done: false }, 10), 9);
  assert.equal(startPage({ rel: "a", pos: 4, done: true }, 10), 3);
  assert.equal(startPage({ rel: "a", pos: 10, done: true }, 10), 0);
  const items = [{ rel: "a" }, { rel: "b" }, { rel: "c" }];
  assert.equal(resumeIndex(items, { a: { rel: "a", pos: 0, done: true } }), 1);
  assert.equal(resumeIndex(items, { a: { rel: "a", pos: 0, done: true }, b: { rel: "b", pos: 0, done: true }, c: { rel: "c", pos: 0, done: true } }), 0);
});

test("a channel goes on with the half watched one, else the newest", () => {
  const vids = ["new", "mid", "old"].map((rel) => ({ rel })), seen = (rel, pos, done) => ({ [rel]: { rel, pos, done } });
  assert.equal(newestIndex(vids, seen("mid", 0, true)), 0);
  assert.equal(newestIndex(vids, { ...seen("old", 190, false), ...seen("mid", 0, true) }), 2);
  assert.equal(newestIndex(vids, seen("new", 0, true)), 1);
  assert.equal(newestIndex(vids, { ...seen("new", 0, true), ...seen("mid", 0, true), ...seen("old", 0, true) }), 0);
});

test("labels", () => {
  assert.equal(clock(65), "1:05");
  assert.equal(clock(3723), "1:02:03");
  assert.equal(bytes(1.4e9), "1.4 GB");
  assert.equal(bytes(700e6), "700 MB");
});

test("clip date comes from the name, else the file time", () => {
  assert.equal(clipDate({ name: "Game 2026-11-30 13-51-49", mtime: 5 }), new Date(2026, 10, 30, 13, 51, 49).getTime());
  assert.equal(clipDate({ name: "shot one", mtime: 5 }), 5);
  assert.equal(clipDate({ name: "Game 2026-13-40 13-51-49", mtime: 5 }), 5);
});

test("sort clips by date, length, size and name", () => {
  const c = (key, name, size, mtime) => ({ key, game: "Game", name, size, mtime });
  const l = [c("a", "Game 2026-11-30 10-00-00", 30, 9), c("b", "clip 10", 10, 100), c("c", "clip 2", 20, 50)];
  const ids = (by, len) => sortClips(l, by, len).map((x) => x.key).join("");
  assert.equal(ids("new"), "abc"); // a is named 2026, the others have 1970 file times
  assert.equal(ids("old"), "cba");
  assert.equal(ids("size"), "acb");
  assert.equal(ids("name"), "cba"); // clip 2 before clip 10
  assert.equal(ids("len", { a: 5, c: 90 }), "cab"); // no length goes last
  assert.equal(sortOf("len", false), "new");
  assert.equal(sortOf("len", true), "len");
  assert.equal(sortOf("zzz", true), "new");
});

test("ytLink accepts only YouTube video links", () => {
  for (const ok of ["https://www.youtube.com/watch?v=aqz-KE-bpKQ", "https://youtu.be/aqz-KE-bpKQ", " https://music.youtube.com/watch?v=x ", "http://m.youtube.com/watch?v=x"]) assert.equal(ytLink(ok), "", ok);
  for (const bad of ["", "hello", "https://vimeo.com/1", "https://youtube.com.evil.com/x", "https://youtu.be/", "youtube.com/watch?v=x", "https://evil.com/?u=https://youtu.be/x"]) assert.match(ytLink(bad), /not a YouTube link/, bad);
});

test("span says hours and minutes", () => {
  assert.deepEqual([20, 2280, 3600, 4800].map(span), ["1 min", "38 min", "1 h", "1 h 20 min"]);
});

test("tonight picks what he opened last, else the newest title never opened", () => {
  const f = (name, mtime) => ({ name, items: [{ rel: name, mtime }] }), show = { name: "Show", items: [1, 2, 3].map((n) => ({ rel: `Show/${n}`, mtime: 5 })) };
  const p = (...l) => Object.fromEntries(l.map(([rel, pos, done = false]) => [rel, { rel, pos, done }]));
  const pick = (prog, ...more) => { const t = tonight([f("Old", 1), f("New", 9), show], prog, 5, ...more); return t && [t.title.name, t.at, t.going]; };
  assert.deepEqual(pick({}), ["New", 0, false]);
  assert.deepEqual(pick({}, (e) => e.rel !== "New"), ["Show", 0, false]); // a file that will not play is no start
  assert.deepEqual(pick({}, undefined, (n) => n === "New"), ["Show", 0, false]); // in the Watched list
  assert.deepEqual(pick(p(["Old", 3])), ["New", 0, false]); // 3 seconds is not a start
  assert.deepEqual(pick(p(["Old", 60])), ["Old", 0, true]);
  assert.deepEqual(pick(p(["Show/1", 0, true], ["Old", 60])), ["Old", 0, true]); // the last line is the newest
  assert.deepEqual(pick(p(["Old", 60], ["Show/1", 0, true])), ["Show", 1, true]); // the next episode
  assert.deepEqual(pick(p(["Show/1", 0, true], ["Show/3", 40])), ["Show", 2, true]); // where he stopped, not the first gap
  assert.deepEqual(pick(p(["Show/3", 0, true])), ["Show", 0, true]); // the end is seen, the start is not
  assert.deepEqual(pick(p(["Old", 60]), undefined, (n) => n === "Old"), ["New", 0, false]); // stopped in the credits, then marked watched
  assert.equal(tonight([], {}, 5), undefined);
  assert.equal(tonight([f("Old", 1)], p(["Old", 0, true]), 5), undefined);
});

test("what he began stands first, the last one opened on top, and a finished one goes back in line", () => {
  const f = (name, ...rels) => ({ name, items: rels.map((rel) => ({ rel })) });
  const all = [f("A", "a"), f("B", "b1", "b2"), f("C", "c"), f("D", "d")];
  const prog = { b1: { rel: "b1", pos: 0, done: true }, c: { rel: "c", pos: 0, done: true }, d: { rel: "d", pos: 90, done: false } };
  assert.deepEqual(begunFirst(all, prog, 5).map((t) => t.name), ["D", "B", "A", "C"]);
  assert.deepEqual(begunFirst(all, {}, 5), all);
});

test("games stand in the order they were played, with the time beside them", () => {
  assert.deepEqual([90, 2400, 3569, 3570, 5400, 36_000].map(hours), ["2 min", "40 min", "59 min", "1 hour", "1 h 30 min", "10 hours"]);
  const g = (name, shop) => ({ name, shop, played: name });
  const t = (game, week, total, last) => ({ game, week, total, last });
  const got = gamesWithTime([g("New", "steam"), g("Old", "epic"), g("Now", ""), g("Siege", null)], [t("Old", 0, 7200, "2026-11-02"), t("Now", 36_000, 90_000, "2026-12-23"), t("Gone", 60, 60, "2026-12-23")]);
  assert.deepEqual(got.map((x) => [x.name, x.of, x.said]), [["Now", "", "10 hours this week"], ["Old", "epic", "2 hours in all"], ["New", "steam", ""]], "a game of a shop that is not on this computer has no row");
  assert.deepEqual([SHOPS[0], SHOPS.at(-1)], [{ v: "steam", title: "Steam" }, { v: "", title: "Other games" }]);
  const now = new Date(2026, 11, 23, 1, 30);
  assert.equal(sinceWords(got[0].time, now), "10 hours this week, last played today");
  assert.equal(sinceWords(t("x", 3600, 3600, "2026-12-22"), now), "1 hour this week, last played yesterday");
  assert.equal(sinceWords(t("x", 0, 7200, "2026-11-02"), now), "2 hours in all, last played on 2 November");
  assert.equal(sinceWords(t("x", 0, 7200, "2025-01-02"), now), "2 hours in all, last played on 2 January 2025");
});

test("a game has the larger of its own time and what the list of apps knows", () => {
  const u = (secs, last, week = 0) => ({ secs, week, last });
  const got = withUsed([{ game: "Kart", week: 60, total: 600, last: "2026-12-20" }, { game: "Gone", week: 0, total: 90, last: "2026-01-01" }], [{ app: "a", played: "Kart" }, { app: "b", played: "Farm" }, { app: "c", played: "Never" }], { a: u(9000, "2026-11-01"), b: u(7200, "2026-12-01"), c: u(9000, "") });
  assert.deepEqual(got.map((t) => [t.game, t.total, t.week, t.last]), [["Kart", 9000, 60, "2026-12-20"], ["Farm", 7200, 0, "2026-12-01"], ["Gone", 90, 0, "2026-01-01"]]);
});

test("the list of games: three orders, a name without its marks, the hours and the last day", () => {
  const g = (name, total) => ({ name, time: total ? { game: name, week: 0, total, last: "2026-12-01" } : undefined });
  const all = [g("R.E.P.O.", 100), g("Ábaco 10", 900), g("Zed", 0), g("Abaco 9", 500)], names = (l) => l.map((x) => x.name);
  assert.deepEqual(names(listed(all, "played")), names(all));
  assert.deepEqual(names(listed(all, "time")), ["Ábaco 10", "Abaco 9", "R.E.P.O.", "Zed"]);
  assert.deepEqual(names(listed(all, "name")), ["Abaco 9", "Ábaco 10", "R.E.P.O.", "Zed"]);
  assert.deepEqual([names(listed(all, "played", "repo")), names(listed(all, "name", "ABACO"))], [["R.E.P.O."], ["Abaco 9", "Ábaco 10"]]);
  assert.deepEqual([2400, 3570, 431_000, 4_500_000].map(shortHours), ["40 min", "1 h", "120 h", "1,250 h"]);
  const now = new Date(2026, 11, 23, 1, 30);
  assert.deepEqual(["2026-12-23", "2026-12-22", "2026-12-17", "2026-12-16", "2025-01-02"].map((d) => lastDay(d, now)), ["Today", "Yesterday", "Thursday", "16 December", "2 January 2025"]);
});

test("the page of a game: its week, and only what was captured in it", () => {
  assert.deepEqual([weekBars(undefined), weekBars([0, 0, 0, 0, 0, 0, 0]), weekBars([60])], [[], [], []], "no bars for days nobody knows");
  assert.deepEqual(weekBars([0, 5400, 0, 0, 0, 0, 0]).slice(0, 2), [{ value: 0, label: "M", tip: "Monday: not played", hi: false }, { value: 5400, label: "T", tip: "Tuesday: 1 h 30 min", hi: true }]);
  const c = (game, name, mtime) => ({ game, name, mtime });
  const all = [c("rdr2", "old", 1), c("Red Dead Redemption", "other", 9), c("Red Dead Redemption 2", "new", 5), c("Desktop", "x", 7)];
  assert.deepEqual(capturesOf(all, "Red Dead Redemption 2").map((x) => x.name), ["new", "old"]);
  assert.deepEqual(capturesOf(all, "!"), []);
});

test("a webtoon is known by its tall pages, and the strip knows the page in front", () => {
  assert.deepEqual([isTall(800, 1200), isTall(800, 2400), isTall(0, 9)], [false, true, false]);
  assert.deepEqual(near(0, 9), [0, 1, 2, 3]);
  assert.deepEqual(near(8, 9), [8, 7]);
  assert.deepEqual([0, 99, 100, 350, 9999].map((y) => pageUnder([0, 100, 300], y)), [0, 0, 1, 2, 2]);
  assert.deepEqual([null, "x", "[1]", '{"A":true}'].map(kept), [{}, {}, {}, { A: true }]);
});

test("a drag picks everything between, and back over them takes them off", () => {
  const all = ["a", "b", "c", "d", "e"];
  assert.deepEqual(stretch(["e"], all, 1, 3, true), ["e", "b", "c", "d"]);
  assert.deepEqual(stretch(["e"], all, 1, 1, true), ["e", "b"]); // back to where it began: the rest is as before
  assert.deepEqual(stretch(["a", "b", "c", "e"], all, 2, 0, false), ["e"]); // started on a picked one, dragged backwards
});

test("a swipe counts when it is long, or quick the same way", () => {
  assert.equal(swipeEnd(-200, 0, 90), true);
  assert.equal(swipeEnd(-40, -1.2, 90), true);
  assert.equal(swipeEnd(-40, 1.2, 90), false); // flicked back again
  assert.equal(swipeEnd(-10, -2, 90), false);
});

test("a chapter that cannot be opened does not count", () => {
  const [a, b] = [{ kind: "cbz" }, { kind: "cbr" }];
  assert.deepEqual([counted([a, b]), counted([b])], [[a], [b]]);
});

test("a title opened again is the last one, so Continue shows it", () => {
  const at = (rel, pos) => ({ rel, pos, done: false }), was = { a: at("a", 5), b: at("b", 6) };
  const now = openedLast(was, at("a", 7));
  assert.deepEqual(Object.keys(now), ["b", "a"]);
  assert.equal(now.a.pos, 7);
  assert.deepEqual(Object.keys(was), ["a", "b"]); // the old one is not touched: the page sees a new one
  const film = (rel) => ({ name: rel, items: [{ rel, mtime: 1 }] });
  assert.equal(tonight([film("a"), film("b")], now, 5).title.name, "a");
});

test("a list of photos takes only what is new to it", () => {
  const f = (path, key = "k") => ({ path, key }), had = { root: "P", library: [f("a"), f("b"), f("c")], review: [f("r")], mark: "1" };
  const now = patched(had, { mark: "2", gone: ["a", "c"], came: [[0, f("new")], [2, f("c", "other")]], review: [] });
  assert.deepEqual(now, { root: "P", library: [f("new"), f("b"), f("c", "other")], review: [], mark: "2" });
  assert.equal(had.library.length, 3); // the list he has on the screen is not touched
  assert.deepEqual(patched(had, { mark: "3", gone: [], came: [], review: [] }).library, had.library);
});

test("continue watching: only what is begun and not finished, the last one opened first", () => {
  const file = (rel, more = {}) => ({ rel, ...more }), show = { name: "Show", items: [file("s1"), file("s2")] }, film = { name: "Film", items: [file("f")] };
  const map = (l) => Object.fromEntries(l.map(([rel, pos, done = false]) => [rel, { rel, pos, done }])), of = (titles, l, seen) => begunNow(titles, map(l), 5, seen).map((x) => [x.title.name, x.at]);
  assert.deepEqual(of([show, film], [["f", 90], ["s1", 0, true]]), [["Show", 1], ["Film", 0]]);
  assert.deepEqual(of([show, film], [["f", 0, true], ["s1", 0, true], ["s2", 0, true]]), []);
  assert.deepEqual(of([show, film], [["f", 3]]), [], "a few seconds are no start");
  assert.deepEqual(of([film], [["f", 90]], () => true), [], "it is on the list of finished ones");
  assert.deepEqual(of([{ name: "Film", items: [file("f", { bad: "HEVC" })] }], [["f", 90]]), []);
  // One video in a channel and in two playlists: twice the same key would leave Watch empty.
  const list = (name) => ({ name, items: [file("v"), file("w")] });
  assert.deepEqual(of([{ name: "Video", items: [file("v")] }, list("A"), list("B")], [["v", 90]]), [["Video", 0]]);
});

test("Skip sponsor shows while one plays, and not in a video that was cut since", () => {
  const l = [{ from: 3, to: 12, of: 20 }, { from: 30, to: 40, of: 0 }];
  assert.deepEqual([2, 2.6, 10.9, 11.5, 35].map((t) => sponsorAt(l, t, 20.4)?.from), [undefined, 3, 3, undefined, 30]);
  assert.equal(sponsorAt(l, 5, 25), undefined);
  assert.equal(sponsorAt(l, 5, NaN)?.from, 3);
});

test("a series that was taken off stays away until his place in it is another one", () => {
  const map = (...l) => Object.fromEntries(l.map(([rel, pos, done = false]) => [rel, { rel, pos, done }])), show = ["A/1", "A/2"].map((rel) => ({ rel }));
  const was = map(["A/1", 0, true], ["A/2", 9], ["B", 7]), off = ["A/2 · 9"];
  assert.equal(offAt(was, 5, off)(show), true);
  assert.equal(offAt(was, 5, off)([{ rel: "B" }]), false);
  assert.equal(offAt(was, 5, off)([{ rel: "C" }]), false, "never opened");
  assert.equal(offAt(was, 5, [])(show), false);
  assert.equal(offAt(map(["A/1", 0, true], ["A/2", 12]), 5, off)(show), false, "he went on");
  assert.equal(offAt(map(["A/2", 9], ["A/1", 0, true]), 5, off)(show), false, "he opened another file of it");
});
