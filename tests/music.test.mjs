// Music: the order of your own songs, the players of the PC in turn, and the place in a song between two events. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { kept, soundOf } from "../src/lib/focus-sound.ts";
import { begins, byLine, inTurn, lookReady, namesOf, nextOf, orderOf, placeNow, prevOf } from "../src/lib/media/play-logic.ts";

const one = (more) => ({ id: "a", app: "Chrome", title: "Two Boats", artist: "Ana Maré", album: "Low Tide", cover: "", playing: false, pos: 0, len: 200, at: 0, rate: 1, can: {}, ...more });

test("a shuffled album has every song once, the pressed one first", () => {
  assert.deepEqual(orderOf(4, false, 2), [0, 1, 2, 3]);
  for (let first = 0; first < 9; first++) {
    const o = orderOf(9, true, first);
    assert.equal(o[0], first);
    assert.deepEqual([...o].sort(), [0, 1, 2, 3, 4, 5, 6, 7, 8]);
  }
  assert.deepEqual([orderOf(0, true), orderOf(1, true)], [[], [0]]);
});

test("the end of the list, repeat, and a press on next", () => {
  assert.deepEqual([nextOf(3, 0, "off"), nextOf(3, 2, "off"), nextOf(3, 2, "all"), nextOf(0, 0, "all")], [1, -1, 0, -1]);
  assert.deepEqual([nextOf(3, 1, "one"), nextOf(3, 1, "one", true), nextOf(1, 0, "one")], [1, 2, 0], "one song repeats, a press leaves it");
  assert.deepEqual([prevOf(3, 1, "off"), prevOf(3, 0, "off"), prevOf(3, 0, "all"), prevOf(0, 0, "all")], [0, 0, 2, 0]);
});

test("the place is counted from what the player said last, and never leaves the song", () => {
  assert.equal(placeNow(one({ playing: true, pos: 10, at: 1000 }), 6000), 15);
  assert.equal(placeNow(one({ playing: true, pos: 10, at: 1000, rate: 2 }), 6000), 20);
  assert.equal(placeNow(one({ playing: false, pos: 10, at: 1000 }), 6000), 10, "a pause stands still");
  assert.equal(placeNow(one({ playing: true, pos: 199, at: 1000 }), 60000), 200);
  assert.equal(placeNow(one({ playing: true, pos: 10, at: 9000 }), 6000), 10, "a clock that is behind does not go back");
  assert.equal(placeNow(one({ playing: true, pos: 10, at: 1000, len: 0 }), 6000), 15, "a player that tells no length");
});

test("the player that plays comes first, ours before another", () => {
  const own = one({ id: "own" }), b = one({ id: "b" }), c = one({ id: "c", playing: true }), ids = (l) => l.map((p) => p.id);
  assert.deepEqual(ids(inTurn(own, [b, c])), ["c", "own", "b"]);
  assert.deepEqual(ids(inTurn({ ...own, playing: true }, [b, c])), ["own", "c", "b"]);
  assert.deepEqual(ids(inTurn(undefined, [])), []);
  assert.deepEqual([begins([b, c], [b, c]), begins([b], [{ ...b, playing: true }]), begins([], [c]), begins([c], [])], [false, true, true, false]);
});

test("two windows of one program are told apart by their song", () => {
  assert.deepEqual(namesOf([one({ id: "1" }), one({ id: "2", title: "Orbit" }), one({ id: "3", app: "Spotify" })]).map((o) => o.label), ["Chrome: Two Boats", "Chrome: Orbit", "Spotify"]);
  assert.deepEqual([byLine(one()), byLine(one({ album: "" })), byLine(one({ artist: "" })), byLine(one({ album: "Two Boats" })), byLine(one({ artist: "", album: "" }))], ["Ana Maré, from Low Tide", "Ana Maré", "Low Tide", "Ana Maré", ""]);
});

test("what plays is kept nowhere", () => {
  const read = (f) => fs.readFileSync(new URL(`../src/lib/media/${f}`, import.meta.url), "utf8");
  for (const f of ["now.svelte.ts", "NowBanner.svelte", "NowSmall.svelte", "play-logic.ts"]) assert.doesNotMatch(read(f), /Storage|console\.|setInterval\(.*invoke|remember\(/, f);
  assert.equal([...read("own.svelte.ts").matchAll(/localStorage\.setItem\((.*)\)/g)].map((m) => m[1]).join(), 'KEEP, JSON.stringify({ volume: this.volume, shuffle: this.shuffle, repeat: this.repeat })', "only how it plays, never what");
});

test("a choice of Focus that is gone becomes the first beat, without a word", () => {
  const there = { beats: ["rain", "flow"], songs: ["a1"], stations: ["https://one.example/live"], now: true }, of = (c, more) => { const s = soundOf(c, { ...there, ...more }); return s && kept(s.kind, s.id); };
  for (const c of ["rain", "flow", "songs:a1", "songs:", "radio:https://one.example/live", "now"]) assert.equal(of(c), c, c);
  for (const c of ["", "jazz-that-was-never-saved", "songs:gone", "radio:https://gone.example/", "import:my-own.mp3"]) assert.equal(of(c), "rain", c);
  assert.equal(of("songs:", { songs: [] }), "rain", "no songs any more");
  assert.equal(of("now", { now: false }), "rain", "a phone has no player of the PC");
  assert.equal(of("gone", { beats: [] }), undefined, "nothing is there to play");
  assert.deepEqual([of("gone", { beats: undefined }), of("songs:x", { songs: undefined }), of("radio:x", { stations: undefined })], ["gone", "songs:x", "radio:x"], "a list that is not read yet decides nothing");
});

test("no sound of Focus comes from YouTube", () => {
  const read = (f) => fs.readFileSync(new URL(`../src/${f}`, import.meta.url), "utf8");
  for (const f of ["lib/focus.svelte.ts", "lib/focus-sound.ts", "routes/plan/focus/Music.svelte", "routes/plan/focus/+page.svelte"]) assert.doesNotMatch(read(f), /youtu|iframe|postMessage/i, f);
});

test("the old cover and its colours stay until both new ones are there", () => {
  assert.equal(lookReady("c1", undefined, undefined), false, "the picture is asked");
  assert.equal(lookReady("c1", "x.jpg", undefined), false, "its colours are read");
  assert.equal(lookReady("c1", "x.jpg", ""), true, "a grey picture has none");
  assert.equal(lookReady("c1", "", undefined), true, "it did not come");
  assert.equal(lookReady("", undefined, undefined), true, "there is none");
});
