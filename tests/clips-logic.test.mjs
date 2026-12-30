// Run: npm test. What a black picture is, which clip gets a picture next, and the folders of games on the Clips page.
import { test } from "node:test";
import assert from "node:assert/strict";
import { lit, DARK, BLACK, moments, glow, unbar, maybeBars, fill, nextLook, looks, groups, groupOf, shelves, onAll, isWhole, pictures, named, sameFile, kindOf, wordsOf, finds } from "../src/lib/media/clips-logic.ts";
import { clipName } from "../src/lib/media/names.ts";

/** A 64 x 36 picture, each pixel from its place: a grey level, or [r, g, b]. */
const shot = (at) => { const px = []; for (let y = 0; y < 36; y++) for (let x = 0; x < 64; x++) { const c = at(x, y); px.push(...(Array.isArray(c) ? c : [c, c, c]), 255); } return px; };
const noise = (x, y, n) => (x * 7 + y * 13) % n;

test("a black frame is black, also with the noise of a video", () => {
  assert.equal(lit(shot(() => 0)), 0);
  assert.equal(lit(shot((x, y) => noise(x, y, 6))), 0); // a JPEG's noise
  assert.equal(lit(shot(() => 16)), 0); // black in a video whose range is read wrong
  assert.ok(lit(shot((x, y) => (y === 35 && x < 30 ? 200 : 0))) < DARK); // a line of small text on black
  assert.ok(lit(shot((x, y) => noise(x, y, 14))) < BLACK); // the first frames of a fade in
  assert.equal(lit([]), 0);
});
test("a dark game is not black", () => {
  const night = shot((x, y) => (y < 28 ? 6 + noise(x, y, 8) : y < 34 ? 20 + noise(x, y, 15) : 12) + (x % 16 === 3 && y > 20 && y < 26 ? 150 : 0)); // sky, ground, lamps
  const cave = shot((x, y) => 8 + noise(x, y, 24));
  const blue = shot((x, y) => [2, 10 + noise(x, y, 8), 60 + noise(x, y, 30)]); // moonlight
  for (const [n, p] of Object.entries({ night, cave, blue })) assert.ok(lit(p) > DARK * 3, `${n}: ${lit(p)}`);
  // one lamp in the dark: a later moment is tried, but it is kept when nothing better comes
  const lamp = lit(shot((x, y) => (x > 30 && x < 36 && y === 18 ? 220 : 5)));
  assert.ok(lamp < DARK && lamp > BLACK, String(lamp));
});
test("a few moments, in order, inside the clip and not too many", () => {
  assert.deepEqual(moments(30).map((t) => +t.toFixed(1)), [1, 3, 8, 9, 16.5, 24]);
  assert.deepEqual(moments(0.4), [0.2]);
  assert.deepEqual(moments(NaN), moments(2));
  assert.deepEqual(moments(Infinity), moments(2));
  for (const d of [0.1, 1, 2, 5, 12, 60, 7200]) { const m = moments(d); assert.ok(m.length >= 1 && m.length <= 6 && m.every((t, i) => t >= 0 && t < d && (!i || t > m[i - 1])), `${d}: ${m}`); }
});

// A 480 x 270 moment of a clip: the picture of a game stands from x0 to x1 and from y0 to y1, the rest is black.
const W = 480, H = 270;
const moment = (at) => { const px = new Uint8Array(W * H * 4); for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) px.fill(at(x, y), (y * W + x) * 4, (y * W + x) * 4 + 3); return px; };
const game = (t) => (x, y) => 40 + ((x * 3 + y * 5 + t * 90) % 180);
const night = (t) => (x, y) => (y > 200 && (x + t * 37) % 60 < 5 ? 190 : noise(x + t, y, 15)); // black with noise, and lamps that pass by
const within = (x0, x1, y0, y1, pic, black = 0) => (x, y) => (x >= x0 && x < x1 && y >= y0 && y < y1 ? pic(x, y) : black);
const seen = (...moments) => moments.map(moment).reduce((l, px) => glow(px, l), undefined);
const three = (f) => seen(f(0), f(1), f(2));
/** The box is the one said, or a few lines smaller: never a black line in it. */
const about = (b, x, y, w, h) => { assert.ok(b, "no bars found"); const off = [b.x - x, b.y - y, x + w - b.x - b.w, y + h - b.y - b.h]; assert.ok(off.every((d) => d >= 0 && d <= 2), `${JSON.stringify(b)}, not ${[x, y, w, h]}`); };

test("black bars at the sides, and all around", () => {
  about(unbar(three((t) => within(24, 456, 0, H, game(t))), W), 24, 0, 432, H); // 16:10 in 16:9
  about(unbar(three((t) => within(24, 456, 0, H, game(t), 16)), W), 24, 0, 432, H); // black read as 16
  about(unbar(three((t) => within(43, 437, 0, H, game(t))), W), 43, 0, 394, H);
  about(unbar(three((t) => within(0, W, 33, 237, game(t))), W), 0, 33, W, 204);
  about(unbar(three((t) => within(24, 456, 20, 250, game(t))), W), 24, 20, 432, 230);
  about(unbar(three((t) => within(24, 456, 0, H, (x, y) => (t === 1 ? game(t) : night(t))(x, y))), W), 24, 0, 432, H); // one bright moment is enough
  const wide = moment(within(24, 456, 0, H, game(0)));
  for (let y = 0; y < H; y++) for (const [x, v] of [[21, 7], [22, 12], [23, 60], [456, 60], [457, 12], [458, 7]]) if (y % 3) wide.fill(v, (y * W + x) * 4, (y * W + x) * 4 + 3); // the soft edge of a small video
  about(unbar(glow(wide), W), 24, 0, 432, H);
});
test("a clock, a small text or a logo in a bar does not save the bar", () => {
  const logo = (f) => (x, y) => (x > 3 && x < 21 && y > 10 && y < 40 ? 230 : x > 459 && x < 478 && y > 240 && y < 252 && (x + y) % 2 ? 200 : f(x, y));
  about(unbar(three((t) => logo(within(24, 456, 0, H, game(t)))), W), 24, 0, 432, H);
});
test("a dark scene is never cut", () => {
  const no = (l, why) => assert.equal(unbar(l, W), undefined, why);
  no(three((t) => night(t)), "a night");
  no(seen(game(0), within(60, 420, 0, H, game(1)), within(60, 420, 0, H, game(2))), "dark sides at two moments of three");
  no(three((t) => (x, y) => (Math.hypot(x - 240, y - 135) < 125 + t ? 180 : 0)), "a torch in the middle");
  no(three((t) => (x, y) => Math.max(0, 200 - Math.hypot((x - 240) * 0.9, y - 135) * 1.2 - t)), "a lamp that fades to the sides");
  no(three((t) => within(70, W, 0, H, game(t))), "one dark side");
  no(three((t) => within(28, 477, 0, H, game(t))), "28 and 3 are not the same");
  no(three((t) => within(164, 316, 0, H, game(t))), "a phone's video: more than a third");
  no(three(() => () => 0), "black");
  no(three((t) => game(t)), "no bars");
});
test("other moments are looked at only when two sides are dark", () => {
  assert.equal(maybeBars(seen(game(0)), W), false);
  assert.equal(maybeBars(seen(within(70, W, 0, H, game(0))), W), false);
  assert.equal(maybeBars(seen(within(24, 456, 0, H, game(0))), W), true);
  assert.equal(maybeBars(seen(within(0, W, 30, 240, game(0))), W), true);
  assert.equal(maybeBars(seen(within(24, 456, 0, H, game(0), 12)), W), true); // the noise of a saved picture
  assert.equal(maybeBars(seen(night(0)), W), true);
});
test("the cut picture has the shape of the video, from the middle", () => {
  assert.deepEqual(fill({ x: 24, y: 0, w: 432, h: 270 }, W, H), { x: 24, y: 13.5, w: 432, h: 243 }); // the top and the bottom go
  assert.deepEqual(fill({ x: 0, y: 30, w: 480, h: 216 }, W, H), { x: 48, y: 30, w: 384, h: 216 }); // or the sides
  assert.deepEqual(fill({ x: 0, y: 0, w: W, h: H }, W, H), { x: 0, y: 0, w: W, h: H });
});

test("pictures: on screen first, new ones before old ones, and each once", () => {
  const c = (key, thumb = "", cloud = false) => ({ key, thumb, cloud });
  const list = [c("a", "a.jpg"), c("b"), c("c", "c.jpg"), c("d"), c("e", "", true), c("f", "f.jpg", true)];
  const next = (skip, seen, looked = {}, many) => { const n = nextLook(list, new Set(skip), new Set(seen), looked, many); return n.make?.key ?? n.check.map((x) => x.key).join(""); };
  assert.equal(next([], ["c", "d"]), "d"); // no picture and on screen
  assert.equal(next(["d"], ["c", "d"]), "c"); // an old picture on screen
  assert.equal(next(["d"], ["c", "d"], { c: 0 }), "b"); // the rest
  assert.equal(next(["b", "d"], []), "acf"); // a file that is only online has a picture that can be checked
  assert.equal(next(["b", "d"], [], {}, 2), "ac");
  assert.equal(next(["b", "d"], [], { a: 0, c: 1, f: 0 }), ""); // all done: a black one is not tried for ever
  assert.equal(next([], ["b"], { b: 1 }), "d"); // nor made again
  assert.equal(next(["d"], [], { b: 0 }), "b"); // it had a picture, and that file is gone
});
test("an old small picture gets sharp on screen first, off screen last, and never on battery saver", () => {
  const c = (key, more = {}) => ({ key, thumb: `${key}.jpg`, cloud: false, small: true, ...more });
  const list = [c("a"), c("b"), c("new", { thumb: "", small: false }), c("d", { small: false }), c("e", { cloud: true })], looked = { a: 0, b: 0, d: 0, e: 0 };
  const next = (seen, sharp, is = looked) => { const n = nextLook(list, new Set(), new Set(seen), is, 6, sharp && new Set(sharp)); return n.make?.key ?? n.sharper?.key ?? n.check.map((x) => x.key).join(""); };
  assert.equal(next(["b"], []), "b");
  assert.equal(next(["b"], ["b"]), "new"); // one with no picture comes before the ones off screen
  assert.equal(next([], ["b"], { ...looked, new: 1 }), "a");
  assert.equal(next(["b"], undefined, { ...looked, new: 1 }), "");
  assert.equal(next(["a"], [], { ...looked, a: 1, new: 1 }), "b"); // black at every moment: there is nothing to make sharp
});

const file = (game, day, name = "x") => ({ game, name, mtime: day });
const said = (g) => g.map((x) => `${x.game} ${x.items.length}`).join(", ");
test("a folder for each game, the most files first, Desktop apart", () => {
  const { desktop, games } = groups([file("B", 1), file("A", 2), file("A", 9), file("A", 5), file("C", 3), file("Desktop", 4), file("Screen Recording", 8), file("Other", 1), file("Other", 2), file("Other", 3), file("Other", 4)]);
  assert.equal(said(games), "A 3, B 1, C 1, Other 4"); // loose files are no game, so they stand last
  assert.deepEqual(games[0].items.map((c) => c.mtime), [9, 5, 2]); // the newest gives the picture
  assert.deepEqual([desktop.game, desktop.items.map((c) => c.mtime)], ["Desktop", [8, 4]]); // the old folder of recordings joins it
  assert.equal(groupOf("Screen Recorder Pro"), "Screen Recorder Pro");
});
test("Desktop is there with no files", () => {
  assert.deepEqual(groups([]), { desktop: { game: "Desktop", items: [] }, games: [] });
});
test("games with a few files stand small at the end, and no game stands twice", () => {
  const names = (l) => l.map((g) => `${g.game}${g.n}`).join();
  const games = [9, 8, 7, 6, 3, 2, 1].map((n) => ({ game: "G", n })), end = { game: "Other", n: 40 };
  const { large, small } = shelves([...games, end]);
  assert.equal(names(large), "G9,G8,G7,G6");
  assert.equal(names(small), "G3,G2,G1,Other40"); // loose files are at the end, however many
  assert.equal(names(shelves(games.slice(0, 6)).large), "G9,G8,G7,G6,G3,G2"); // two small ones are no part of their own
  assert.equal(shelves(games.slice(2)).small.length, 0); // nor are they when few large ones stand above
  assert.deepEqual(shelves([]), { large: [], small: [] });
});
test("All clips has the posters of the games with the most files, and no loose files", () => {
  const all = [{ game: "A", n: 9 }, { game: "Other", n: 8 }, { game: "B", n: 7 }, { game: "C", n: 6 }];
  const on = (...posters) => onAll(all, (g) => (posters.includes(g) ? "p" : "")).map((g) => g.game).join("");
  assert.equal(on("C", "A", "Other"), "AC"); // a game without a poster is left out
  assert.equal(on(), "ABC"); // none has one: they show what they have
  assert.equal(onAll(Array.from({ length: 40 }, (_, i) => ({ game: `G${i}`, n: 1 })), () => "p").length, 8);
});
test("a folder shows wide art, then the poster, then a frame of a clip", () => {
  const seen = (art, frame, stand) => pictures({ wide: "", poster: "", ...art }, frame, stand).map((p) => p.src + (p.frame ? "!" : "")).join();
  assert.equal(seen({ wide: "w", poster: "p" }, "f"), "w,p,f!");
  assert.equal(seen({ poster: "p" }, "f"), "p,f!");
  assert.equal(seen({}, "f"), "f!");
  assert.equal(seen({}, ""), ""); // then the drawn tile
  assert.equal(seen({ wide: "w", poster: "p" }, "f", true), "p,w,f!"); // a box that stands
});
test("art of another shape than its box shows whole", () => {
  assert.ok(!isWhole(616, 353) && !isWhole(1920, 1080) && !isWhole(480, 720, true) && !isWhole(1000, 1480, true));
  assert.ok(isWhole(600, 900) && isWhole(460, 215) && isWhole(800, 800)); // a poster, a header and a square in a box that lies
  assert.ok(isWhole(616, 353, true));
});
test("the date in the name says which is the newest, not the copy's date", () => {
  const { games } = groups([file("A", 9e12, "A 2025-01-01 10-00-00"), file("A", 1, "A 2026-01-01 10-00-00")]);
  assert.equal(games[0].items[0].name, "A 2026-01-01 10-00-00");
});
test("a game is found by a part of its name", () => {
  const all = [{ game: "R.E.P.O." }, { game: "Pokémon" }, { game: "Rocket League" }];
  const hits = (q) => named(all, q).map((g) => g.game).join();
  assert.equal(hits("repo"), "R.E.P.O.");
  assert.equal(hits("pokemon"), "Pokémon");
  assert.equal(hits("t le"), "Rocket League");
  assert.equal(hits(" "), "R.E.P.O.,Pokémon,Rocket League");
  assert.equal(hits("zzz"), "");
});

test("a file from the pill is found in the list", () => {
  assert.ok(sameFile("C:\\Users\\X\\OneDrive\\03_Gaming\\Clips\\A\\a.mp4", "C:/Users/x/OneDrive/03_Gaming/Clips/A/a.mp4"));
  assert.ok(!sameFile("C:/a/b.mp4", "C:/a/c.mp4"));
  assert.deepEqual(["C:/x/a.PNG", "C:/x/a.mp4", "C:/x/a.png.mkv"].map(kindOf), ["shots", "clips", "clips"]);
});
test("a recording is called by its game", () => {
  const called = (game, name) => clipName({ game, name });
  assert.equal(called("Siege", "Siege Recording 2026-07-01 09-08-07"), "Siege");
  assert.equal(called("Siege", "Boss Recording 2026-07-01 09-08-07"), "Boss");
  assert.equal(called("Desktop", "Screen Recording 2026-07-01 09-08-07"), "Desktop");
  assert.equal(called("Desktop", "Clip 2026-07-01 09-08-07"), "Desktop");
  assert.equal(called("Desktop", "clip 2"), "clip 2"); // a name somebody gave it
});

test("the search over photos and screenshots wants every word, in any order", () => {
  const list = ["R.E.P.O. December 2026", "Pokémon July 2025", "Siege July 2026 my best round"], says = list.map(wordsOf);
  const hits = (q) => finds(list, says, q).map((s) => s.split(" ")[0]).join();
  assert.equal(hits("july"), "Pokémon,Siege");
  assert.equal(hits("2026 jul"), "Siege");
  assert.equal(hits("repo"), "R.E.P.O.");
  assert.equal(hits("pokemon 2026"), "");
  assert.equal(finds(list, [], "  . "), list, "nothing typed: the same list, so nothing is drawn again");
});

test("the search for pictures goes on where it stopped, and gives what a search from the top gives", () => {
  const list = Array.from({ length: 300 }, (_, i) => ({ key: `k${i}`, thumb: i % 3 ? "t" : "", cloud: i % 11 === 0, small: i % 2 === 0 }));
  const skip = new Set(), seen = new Set(), looked = { k6: 1, k7: true }, sharp = new Set(), next = looks(list, skip, seen, looked);
  for (let n = 0; ; n++) {
    seen.clear(); for (let k = 0; k < 4; k++) seen.add(`k${(n * 7 + k) % 320}`); // he scrolls, and some of the keys are of other lists
    const can = n % 5 ? sharp : undefined, got = next(can);
    assert.deepEqual(got, nextLook(list, skip, seen, looked, 6, can));
    if (got.sharper) sharp.add(got.sharper.key);
    else if (got.make) { skip.add(got.make.key); got.make.thumb = "t"; }
    else if (got.check.length) for (const c of got.check) { skip.add(c.key); looked[c.key] = true; }
    else if (can) break;
  }
  assert.ok(list.every((c) => skip.has(c.key) || c.cloud || c.key in looked));
  let reads = 0;
  const big = Array.from({ length: 60_000 }, (_, i) => ({ key: `b${i}`, cloud: false, small: false, get thumb() { reads++; return "t"; } })), done = new Set(), after = looks(big, done, new Set(), {});
  for (let n = 0; n < 1000; n++) for (const c of after().check) done.add(c.key);
  assert.ok(reads < 200_000, `${reads} reads`);
});
