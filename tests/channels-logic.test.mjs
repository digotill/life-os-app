import test from "node:test";
import assert from "node:assert/strict";
import { ago, begun, checkedAt, facts, fresh, hereOf, leaving, linkFor, linkKind, offerOf, newOf, playable, standing, tileNote, tilesOf } from "../src/lib/media/channels-logic.ts";

const now = new Date(2026, 11, 20, 12, 0);
const utc = (d) => d.toISOString().slice(0, 16).replace("T", " ");
const back = (days) => utc(new Date(now.getTime() - days * 864e5));
const vid = (id, more = {}) => ({ id, title: `Video ${id}`, at: back(1), secs: 600, mark: "", rel: `Channels/${id}`, art: "", state: "here", why: "", path: `/v/${id}.mp4`, size: 1e8, leaves: 0, ...more });
const channel = (id, videos, more = {}) => ({ id, kind: "channel", name: `Name ${id}`, first: 3, most: 10, why: "", videos, ...more });
const view = (sources, more = {}) => ({ sources, others: [], here: true, checked: 0, note: "", used: 0, room: 50e9, ...more });
const seen = (...l) => Object.fromEntries(l.map(([id, pos, done = false]) => [`Channels/${id}`, { rel: `Channels/${id}`, pos, done }]));

test("a link is a video, a channel, a playlist, or a video in a playlist", () => {
  const kind = (l) => linkKind(l).kind;
  assert.equal(kind("https://www.youtube.com/watch?v=aqz-KE-bpKQ"), "video");
  assert.equal(kind("https://youtu.be/aqz-KE-bpKQ?t=4"), "video");
  assert.equal(kind("https://www.youtube.com/shorts/aqz-KE-bpKQ"), "video");
  for (const c of ["@NightSky", "@NightSky/videos", "channel/UCabc", "c/Night", "user/night"]) assert.equal(kind(`https://www.youtube.com/${c}`), "channel", c);
  assert.equal(kind("https://www.youtube.com/playlist?list=PL12345678901234567"), "playlist");
  const both = linkKind("https://www.youtube.com/watch?v=aqz-KE-bpKQ&list=PL12345678901234567&index=3");
  assert.deepEqual([both.kind, both.list], ["both", "https://www.youtube.com/playlist?list=PL12345678901234567"]);
  assert.equal(kind("https://youtu.be/aqz-KE-bpKQ?list=PL12345678901234567"), "both");
  // A mix and "Watch later" are no playlist to download: the video alone.
  for (const l of ["RDaqz-KE-bpKQ", "WL"]) assert.equal(kind(`https://www.youtube.com/watch?v=aqz-KE-bpKQ&list=${l}`), "video", l);
  assert.match(linkKind("https://vimeo.com/1").problem, /not a YouTube link/);
  assert.equal(kind("https://vimeo.com/1"), "");
});

test("a link goes to the window it was made for", () => {
  const video = "https://youtu.be/aqz-KE-bpKQ", list = "https://www.youtube.com/playlist?list=PL12345678901234567", who = "https://www.youtube.com/@NightSky", both = `${video}?list=PL12345678901234567`;
  assert.deepEqual([video, both].map((l) => linkFor(` ${l} `, "video")), [{ link: video, problem: "" }, { link: both, problem: "" }]);
  assert.deepEqual([who, list, both].map((l) => linkFor(l, "channel").link), [who, list, list], "a video in a playlist gives the playlist");
  assert.match(linkFor(who, "video").problem, /One video at a time/);
  assert.match(linkFor(video, "channel").problem, /one video/);
  assert.match(linkFor("https://vimeo.com/1", "channel").problem, /not a YouTube link/);
});

test("dates read like a person says them", () => {
  assert.deepEqual([0, 1, 4].map((n) => ago(back(n), now)), ["Today", "Yesterday", "4 days ago"]);
  assert.equal(ago(back(12), now), "8 Dec");
  assert.match(ago(back(400), now), /2025$/);
  assert.equal(ago("", now), "");
  assert.equal(ago("nonsense", now), "");
  const at = (days) => now.getTime() / 1000 + days * 86400;
  assert.deepEqual([at(-1), at(0), at(1), at(3), 0].map((t) => leaving(t, now)), ["Goes today", "Goes today", "Goes tomorrow", "Goes in 3 days", ""]);
  assert.equal(checkedAt(0, now), "Not checked yet");
  assert.equal(checkedAt(new Date(2026, 11, 20, 9, 5).getTime() / 1000, now), "Last check 09:05");
  assert.equal(checkedAt(new Date(2026, 11, 19, 21, 5).getTime() / 1000, now), "Last check yesterday, 21:05");
});

test("the row shows what is here or comes, unwatched, newest first", () => {
  const v = view([
    channel("a", [vid("a1", { state: "wait", at: back(0) }), vid("a2", { at: back(3) }), vid("a3", { at: back(5) }), vid("a4", { state: "gone" }), vid("a5", { state: "failed" })]),
    channel("b", [vid("b1", { at: back(2) }), vid("a2", { at: back(3) })]),
    { ...channel("p", [vid("p1", { at: back(0) })]), kind: "playlist" },
  ]);
  const ids = (x, s = {}) => fresh(x, s).map((n) => n.id);
  assert.deepEqual(ids(v), ["a1", "b1", "a2", "a3"]); // one time each, and no playlist
  assert.deepEqual(ids(v, seen(["a2", 0, true], ["a3", 90])), ["a1", "b1", "a3"]); // watched goes, begun stays
  assert.equal(fresh(v, {})[1].from, "Name b");
  assert.equal(fresh(v, {}, 2).length, 2);
});

test("a computer that downloads nothing shows the newest few of each channel", () => {
  const gone = [1, 2, 3, 4, 5].map((n) => vid(`g${n}`, { state: "gone", at: back(n), mark: n === 1 ? "short" : "" }));
  assert.deepEqual(fresh(view([channel("a", gone)], { here: false }), {}).map((v) => v.id), ["g2", "g3", "g4"]);
  assert.deepEqual(fresh(view([channel("a", gone)], { here: true }), {}), []); // here they were cleaned or never came
});

test("each line says where its video stands", () => {
  const go = (id, more = {}) => ({ note: "", id, link: false, title: "", pct: 41.7, speed: "", eta: "01:20", stamp: 1, ...more });
  const say = (v, s = {}, live) => standing(v, s, live, now);
  assert.equal(say(vid("x", { state: "wait" }), {}, go("x")), "Downloading · 41% · 01:20 left");
  assert.equal(say(vid("x", { state: "wait" }), {}, go("x", { link: true })), "Waiting to download"); // a pasted link of the same video
  assert.equal(say(vid("x", { state: "wait" }), {}, go("y")), "Waiting to download");
  assert.equal(say(vid("x", { state: "failed", why: "Private." })), "Private.");
  assert.equal(say(vid("x")), "");
  assert.equal(say(vid("x"), seen(["x", 125])), "Stopped at 2:05");
  assert.equal(say(vid("x", { leaves: now.getTime() / 1000 + 2 * 86400 }), seen(["x", 0, true])), "Watched · Goes in 2 days");
  assert.equal(say(vid("x", { mark: "kept" }), seen(["x", 0, true])), "Watched · Kept");
  assert.equal(say(vid("x", { state: "gone" }), seen(["x", 0, true])), "Watched");
  assert.equal(facts(vid("x", { mark: "stream", at: back(0) }), now), "Today · Recording of a live stream");
  assert.equal(facts(vid("x", { mark: "live", secs: 0, at: "" }), now), "Live, or not started yet");
});

test("a tile counts what is left", () => {
  const two = [vid("1"), vid("2"), vid("3", { state: "gone" })];
  const note = (s, p = {}, here = true) => tileNote(s, p, here);
  assert.equal(note(channel("a", two)), "2 to watch");
  assert.deepEqual(newOf(channel("a", two), seen(["1", 0, true]), true).map((v) => v.id), ["2"]);
  assert.equal(note(channel("a", two), seen(["1", 0, true], ["2", 0, true])), "Nothing new");
  assert.equal(note(channel("a", [])), "Not checked yet");
  assert.equal(note(channel("a", two, { why: "The channel is gone." })), "The channel is gone.");
  assert.equal(note({ ...channel("p", two), kind: "playlist" }, seen(["1", 0, true])), "1 of 3 watched");
  // The other computer has none of them, and its tile says the same as its row.
  const away = channel("a", [1, 2, 3, 4].map((n) => vid(`g${n}`, { state: "gone" })));
  assert.deepEqual([note(away, {}, false), fresh(view([away], { here: false }), {}).length], ["3 to watch", 3]);
});

test("videos of a channel he follows no more get a tile of their own", () => {
  const a = channel("a", [vid("1")]);
  assert.deepEqual(tilesOf(view([a])).map((s) => s.id), ["a"]);
  const all = tilesOf(view([a], { others: [vid("9"), vid("8")] }));
  assert.deepEqual(all.map((s) => [s.name, tileNote(s, {}, true)]), [["Name a", "1 to watch"], ["Other videos", "2 videos"]]);
  assert.deepEqual(fresh(view([], { others: [vid("9")] }), {}), []); // not new
});

test("a playlist says how big it is, and when it does not fit", () => {
  const look = (size, room) => offerOf({ id: "PL", kind: "playlist", name: "L", count: 24, size, room, had: false });
  assert.match(look(3e9, 40e9).size, /^24 videos, about /);
  assert.equal(look(3e9, 40e9).warn, "");
  assert.match(look(60e9, 40e9).warn, /^Only about .* fits/);
  assert.match(look(3e9, 0).warn, /no room/);
  assert.match(offerOf({ count: 1, size: 1e8, room: 5e9 }).size, /^1 video, /);
});

test("the banner goes on with a begun video, and with the rest of a playlist", () => {
  const v = view([channel("a", [vid("a1"), vid("a2")]), { ...channel("p", [vid("p1"), vid("p2"), vid("p3", { state: "gone" })]), kind: "playlist" }]);
  assert.deepEqual(begun(v, {}), []);
  assert.deepEqual(begun(undefined, {}), []);
  assert.deepEqual(begun(v, seen(["a2", 60], ["p2", 60])).map((t) => [t.name, t.items.map((i) => i.rel)]), [["Video a2", ["Channels/a2"]], ["Name p", ["Channels/p1", "Channels/p2"]]]);
  assert.deepEqual(begun(v, seen(["a2", 60, true], ["a1", 3])), []); // done, and 3 seconds is no start
  assert.deepEqual(playable(vid("a1"), "Name a"), { name: "Video a1", sub: "Name a", path: "/v/a1.mp4", rel: "Channels/a1" });
});

test("the videos of channels on this PC stand once in one list, the newest first", () => {
  const two = channel("b", [vid("2", { at: back(1) }), vid("3", { at: back(3) })]), v = view([channel("a", [vid("1", { at: back(5) }), vid("2", { at: back(1) }), vid("4", { state: "gone" })]), two]);
  assert.deepEqual(hereOf(v).map((e) => e.name), ["Video 2", "Video 3", "Video 1"]);
  assert.deepEqual(hereOf(undefined), []);
});
