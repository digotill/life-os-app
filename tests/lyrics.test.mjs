// Media > Lyrics: when each word is sung, how the rows stand, and where a letter is at a second of the song.
import { test } from "node:test";
import assert from "node:assert/strict";
import { chance, lineAt, linesOf, meaningOf, nameLine, timed, LEAD } from "../src/lib/media/lyrics/words.ts";
import { back, between, cornersOf, follow, hold, jointOf, legible, keyOf, kindsOf, put, sceneOf } from "../src/lib/media/lyrics/scene.ts";
import { drop, pose, wayOf } from "../src/lib/media/lyrics/motion.ts";
import { looks, rgb } from "../src/lib/media/lyrics/colours.ts";
import { Lead, restAt, SongClock } from "../src/lib/media/lyrics/clock.ts";

const given = (all) => all.map(([at, text, words = []]) => ({ at, end: 0, text, words }));
const SONG = given([[5, "We walk along the shore"], [8, "The walls begin to shake"], [11, "Hold on to the light"], [13, "My heart is a paper boat"], [16, "Now all my towers fall"], [19, "Hold on to the light"], [21, "My heart is a paper boat"], [24, ""], [50, "Goodnight"]]);
const lines = linesOf(SONG, { title: "Low Tide" });

test("a word is known by what it says, in capitals, with a comma or without its last letter", () => {
  for (const [w, m] of [["SHAKE,", "shake"], ["fallin'", "fall"], ["“Fire”", "fire"], ["Shakespeare", undefined], ["fireman", undefined], ["", undefined], ["heart's", "heart"]]) assert.equal(meaningOf(w), m, w);
});

test("each word gets a time in its own line, and a time that is given stays", () => {
  const words = timed(SONG[0], 8);
  assert.equal(words.length, 5);
  assert.ok(words[0].at === 5 && words.every((w, i) => !i || w.at > words[i - 1].at) && words.at(-1).at < 8);
  assert.deepEqual(timed({ at: 1, end: 3, text: "a b", words: [{ at: 1, text: "a " }, { at: 2.5, text: "b" }] }, 9).map((w) => [w.at, w.text]), [[1, "a"], [2.5, "b"]]);
  assert.deepEqual(timed({ at: 1, end: 0, text: " ", words: [] }, 2), []);
});

test("the lines follow each other, and none is on the stage before the one ahead has left", () => {
  assert.ok(lines[0].name && lines[0].from === 0, "the name comes first");
  for (const [i, l] of lines.entries()) { assert.ok(l.to > l.from && l.words.length, JSON.stringify(l)); if (i) assert.ok(l.from >= lines[i - 1].to - 1e-6, `${i}`); }
  assert.ok(lines.some((l, i) => i && l.name), "and again in a long pause");
  assert.deepEqual(lines.filter((l) => l.bright).map((l) => l.words[0].text).filter((w) => !["Hold", "My"].includes(w) && !SONG[2].text.includes(w) && !SONG[3].text.includes(w)), []);
  assert.equal(lineAt(lines, -1), -1);
  assert.equal(lineAt(lines, lines[2].from), 2);
  assert.deepEqual(linesOf([], { title: "x" }), []);
});

test("a very long line comes in parts, with no word lost", () => {
  const text = "And then we ran all the way down to the harbour, where the last of the ferries was waiting for us", all = linesOf(given([[1, text], [9, "Go"]]), { title: "x" }).filter((l) => !l.name);
  assert.ok(all.length > 2);
  assert.equal(all.slice(0, -1).flatMap((l) => l.words.map((w) => w.text)).join(" "), text);
});

const measure = (t, f) => t.length * (f.kind === "soft" ? 0.38 : 0.45 + f.wide * 0.07), tools = { measure, hole: (t) => (/[oadeAOD]/.test(t) ? { x: 0.3, y: -0.3, r: 0.1, k: 0 } : undefined) };
const ALL = ["stack", "poster", "giant", "alone", "path", "corner", "wheel"];

test("in each way to stand no word is lost, and the camera has the one that is sung in sight", () => {
  const more = linesOf(given([[1, "Go"], [3, "I never thought that we would be here tonight"], [9, "Oh my supercalifragilisticexpialidocious love"]]), { title: "x" });
  for (const l of [...lines, ...more, nameLine("Supercalifragilisticexpialidocious", 0, Infinity)]) for (const kind of ALL) for (const calm of [false, true]) {
    if (kind === "giant" && (!keyOf(l) || keyOf(l) < l.words.length - 2)) continue; // kindsOf never takes it then
    const s = sceneOf(l, kind, 1.6, tools, calm), name = `${kind} ${l.words.map((w) => w.text).join(" ")}`;
    assert.deepEqual(new Set(s.spots.map((p) => p.word)), new Set(l.words), name);
    assert.ok(s.box.every(Number.isFinite) && s.views.length && s.views.every((v, i) => v.h > 0 && v.dur > 0 && Number.isFinite(v.x + v.y + v.a) && Math.abs(v.w / v.h - 1.6) < 1e-6 && (!i || v.at >= s.views[i - 1].at)), name);
    if (!l.name && !calm) for (const p of s.spots) {
      const v = s.views.filter((v) => v.at <= p.word.at - 0.25).at(-1), mid = put({ x: p.x, y: p.y, a: p.turn, s: 1 }, { x: p.w / 2, y: -p.size * 0.35, a: 0, s: 1 }), seen = put(back({ x: v.x, y: v.y, a: v.a, s: 1 }), { ...mid, a: 0, s: 1 });
      assert.ok(Math.abs(seen.x) < v.w * 0.55 && Math.abs(seen.y) < v.h * 0.5, `${name}: ${p.text}`);
    }
  }
});

test("every word that was sung is whole in sight, on a stage of any shape, and large enough to read in rows", () => {
  const long = linesOf(given([[1, "I never thought that we would be here tonight"], [9, "Oh my supercalifragilisticexpialidocious love"]]), { title: "x" });
  for (const shape of [0.45, 0.76, 1, 1.6, 3.2]) for (const l of [...lines, ...long]) for (const kind of ALL) {
    if (kind === "giant" && (!keyOf(l) || keyOf(l) < l.words.length - 2)) continue;
    const s = sceneOf(l, kind, shape, tools), name = `${kind} ${shape} ${l.words.map((w) => w.text).join(" ")}`;
    for (const v of s.views) for (const p of s.spots) {
      if (p.word.at - 0.27 > v.at) continue;
      for (const [x, y] of cornersOf(p)) { const q = put(back({ x: v.x, y: v.y, a: v.a, s: 1 }), { x, y, a: 0, s: 1 }); assert.ok(Math.abs(q.x) < v.w * 0.47 && q.y > -v.h * 0.42 && q.y < v.h * 0.36, `${name}: ${p.text}`); }
    }
    if (kind === "poster" && shape <= 1.6 && l.words.every((w) => w.text.length < 20)) assert.ok(legible(s) > 0.03, `${name}: ${legible(s)}`);
  }
});

test("the camera steps back no more than it must, and beside the menu", () => {
  const c = { x: 0, y: 0, a: 0.3, h: 10 };
  assert.deepEqual(hold(c, [[0, 0], [1, 1]], 1), { ...c }, "all is in sight: nothing moves");
  const far = hold(c, [[9, 0]], 1);
  assert.ok(far.h === 10 && far.x > 0, "one word at the side: it only turns to it");
  assert.ok(hold(c, [[-20, 0], [20, 0]], 1).h > 40);
  const side = hold({ ...c, a: 0 }, [[-4, 0], [4, 0]], 1, { up: 0.4, down: 0.4, wide: 1, left: 0.2 });
  assert.ok(side.h === 10 && Math.abs(-4 - side.x - -3) < 1e-9, JSON.stringify(side));
});

test("a line never stands like the one before, and a way that cannot be is not taken", () => {
  const kinds = kindsOf(lines);
  assert.equal(kinds.length, lines.length);
  lines.forEach((l, i) => { if (l.name) assert.equal(kinds[i], "poster"); else if (i && l.words.length > 2) assert.notEqual(kinds[i], kinds[i - 1]); });
});

test("the next line lies beside this one or whole inside a hole", () => {
  for (let i = 0; i + 1 < lines.length; i++) for (const dive of [0, 1]) {
    const a = sceneOf(lines[i], "path", 1.6, tools), b = sceneOf(lines[i + 1], "stack", 1.6, tools), j = jointOf(a, b, `s${i}`, tools, { dive });
    assert.ok([j.x, j.y, j.a, j.s].every(Number.isFinite) && j.s > 0);
    if (!j.dive) { assert.ok(!dive || j.s > 0.1); continue; }
    const v = b.views[0], { spot, hole } = j.dive, at = put({ x: spot.x, y: spot.y, a: spot.turn, s: spot.size }, { x: hole.x, y: hole.y, a: 0, s: 1 });
    for (const [x, y] of [[-1, -1], [1, 1], [1, -1]]) { const c = put(j, { x: v.x + (x * v.w) / 2, y: v.y + (y * v.h) / 2, a: 0, s: 1 }); assert.ok(Math.hypot(c.x - at.x, c.y - at.y) <= hole.r * spot.size, "a corner of the view looks out of the hole"); }
  }
});

test("a place there and back is the same, and the camera never jumps", () => {
  const p = { x: 3, y: -2, a: 0.7, s: 0.04 }, o = put(p, back(p));
  assert.ok(Math.abs(o.x) + Math.abs(o.y) + Math.abs(o.a) + Math.abs(o.s - 1) < 1e-9);
  const a = { x: 0, y: 0, a: 0, h: 10 }, b = { x: 4, y: 2, a: 1, h: 0.1 };
  assert.deepEqual(between(a, b, 0), a);
  const end = between(a, b, 1); assert.ok(Math.abs(end.x - 4) + Math.abs(end.h - 0.1) < 1e-9);
  const views = [[0, a], [1, b], [1.3, { x: 5, y: 2, a: 1, h: 0.4 }], [1.5, a]].map(([at, v]) => ({ ...v, at, dur: 0.8, hop: 0.2 }));
  let was = follow(views, 0);
  for (let t = 0; t < 3; t += 1 / 240) { const c = follow(views, t), z = Math.min(c.h, was.h); assert.ok(Math.hypot(c.x - was.x, c.y - was.y) < 0.35 * Math.max(z, 0.35) && Math.abs(Math.log(c.h / was.h)) < 0.12, `${t}`); was = c; }
});

test("a letter stands in its place when its word was sung, and calm only fades it in", () => {
  const l = lines.find((l) => l.words.some((w) => w.text === "walk")), word = l.words.find((w) => w.text === "walk");
  const k = { word, x: 1, y: -0.3, size: 1, i: 1, n: 4, cx: 1.2, cy: -0.35, r: [0.2, 0.4, 0.6, 0.8] };
  for (const way of ["right", "tilt", "up", "through", "fade"]) {
    assert.ok(pose(k, l, word.at - 1, way, false).alpha < 0.01, way);
    const at = pose(k, l, word.at + 0.9, way, false);
    assert.ok(Math.hypot(at.x - k.x, at.y - k.y) < 0.06 && at.alpha > 0.98, `${way} ${JSON.stringify(at)}`);
  }
  const calm = pose({ ...k, word: { ...word, mean: "shake" } }, l, word.at + 1, "fade", true);
  assert.deepEqual([calm.x, calm.y, calm.turn, calm.fx], [k.x, k.y, 0, 0], "calm: it only comes and goes");
  assert.ok(["right", "tilt", "up", "through", "fade"].includes(wayOf(l)) && chance("a") === chance("a") && chance("a") !== chance("a", 1));
});

test("what falls comes to the floor and stays there", () => {
  assert.equal(drop(300, 3000, 0), 0);
  for (let t = 0; t < 3; t += 0.02) assert.ok(drop(300, 3000, t) <= 300.001 && drop(300, 3000, t) >= 0, `${t}`);
  assert.equal(drop(300, 3000, 3), 300);
  assert.equal(drop(0, 3000, 1), 0);
});

test("words can be read in the light, whatever the cover", () => {
  const lum = (c) => { const [r, g, b] = rgb(c).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
  for (let h = 0; h < 360; h += 15) for (const d of [0, 40, 110, 180]) for (const c of [0.02, 0.1, 0.25]) for (const look of looks([{ l: 0.5, c, h }, { l: 0.6, c, h: h + d }])) for (const g of [look.base, look.light]) {
    assert.ok(ratio(look.ink, g) > 4.5, `ink ${h} ${d} ${c} ${ratio(look.ink, g)}`);
    assert.ok(ratio(look.lit, g) > 3, `lit ${h} ${d} ${c} ${ratio(look.lit, g)}`);
  }
});

test("the second of the song is smooth, and jumps when the song does", () => {
  const c = new SongClock();
  let t = c.next(10, 0, true), told = 10;
  for (let i = 0; i < 120; i++) { told += 1 / 60; const n = c.next(told + (i % 30 ? 0 : 0.12), 1 / 60, true); assert.ok(n > t && n - t < 0.05, `${i}`); t = n; }
  assert.ok(Math.abs(t - told) < 0.1);
  assert.equal(c.next(80, 1 / 60, true), 80);
  assert.equal(c.next(80.3, 1 / 60, false), 80.3, "a song that stands is where it stands");
});

test("a pause lets the line arrive and stand, and going on never steps back", () => {
  const w = (at) => ({ at }), lines = [{ from: 10, to: 14, words: [w(10.1), w(11)] }, { from: 14, to: 20, words: [w(14.2), w(16)] }];
  assert.equal(restAt(lines, 5), 5, "nothing on the stage yet");
  assert.equal(restAt(lines, 10.4), 12.6, "all words are there");
  assert.equal(restAt(lines, 13), 13, "it stands already");
  assert.equal(restAt(lines, 13.9), 17.6, "one that leaves gives way to the next");
  assert.ok(restAt(lines, 19.9) > 20.5, "the last one leaves");
  const quick = [{ from: 10, to: 10.6, words: [w(10.2), w(10.5)] }, { from: 10.6, to: 14, words: [w(10.9)] }];
  assert.equal(restAt(quick, 10.3), 12.5, "one that goes before its last word stands gives way to the next");
  const lead = new Lead(); let t = 10.4, was = lead.next(t, 0, true, t);
  for (let i = 0; i < 200; i++) { const n = lead.next(t, 1 / 60, false, 12.6); assert.ok(n >= was && n - was < 0.02); was = n; }
  assert.ok(Math.abs(was - 12.6) < 1e-9);
  for (let i = 0; i < 300; i++) { const n = lead.next((t += 1 / 60), 1 / 60, true, t); assert.ok(n > was && n - was < 0.02); was = n; }
  assert.equal(was, t, "the song has caught up");
  lead.next(t, 1, false, t + 1);
  assert.equal(lead.next(100, 0.016, true, 100), 100, "a jump in the song is one on the stage");
});
