// The idle screen: when it comes, what ends it, and when it draws.
import { test } from "node:test";
import assert from "node:assert/strict";
import { LAST, NAMES, STEP, Wait, endsIt, everyOf, heldBy, minutesOf, outOf, rounds } from "../src/lib/idle/idle-logic.ts";
import { scenes } from "../src/lib/idle/scenes.ts";
import { ENTER, pull, pulled } from "../src/lib/idle/enter.ts";
import { LEAVE, LEAVES, unpull } from "../src/lib/idle/leave.ts";

// ---- When it comes ----

const quiet = { on: true, seen: true, playing: false, trailer: false, picture: false, dialog: false, form: false, jarvis: false, music: false, focus: false, talking: false, recording: false };

test("nothing holds it back on a quiet page, and each busy thing does", () => {
  assert.equal(heldBy(quiet), "");
  for (const k of ["playing", "trailer", "picture", "dialog", "form", "jarvis", "talking", "recording", "music"]) assert.equal(heldBy({ ...quiet, [k]: true }), k);
  assert.equal(heldBy({ ...quiet, on: false }), "off");
  assert.equal(heldBy({ ...quiet, seen: false }), "hidden");
});

test("a focus session may have it, with its beats on", () => {
  assert.equal(heldBy({ ...quiet, focus: true }), "");
  assert.equal(heldBy({ ...quiet, focus: true, music: true }), "");
  assert.equal(heldBy({ ...quiet, focus: true, playing: true }), "playing");
});

test("it comes after the minutes, and any use starts them again", () => {
  const w = new Wait(0), five = 5 * 60_000;
  let came = 0;
  const run = (from, to, held = false) => { for (let t = from; t <= to; t += STEP) if (w.due(t, five, held)) came ||= t; };
  run(STEP, 4 * 60_000);
  w.use(4 * 60_000 + 5000);
  run(4 * 60_000 + STEP, 8 * 60_000);
  assert.equal(came, 0);
  run(8 * 60_000 + STEP, 12 * 60_000);
  assert.equal(came, 9 * 60_000 + STEP); // five minutes after the key at 4:05, seen at the next look
});

test("a film starts the minutes again: it never comes seconds after the end", () => {
  const w = new Wait(0), five = 5 * 60_000;
  let came = 0;
  for (let t = STEP; t <= 20 * 60_000; t += STEP) if (w.due(t, five, t < 10 * 60_000)) came ||= t;
  assert.equal(came, 10 * 60_000 - STEP + five);
});

test("after the computer slept the minutes start again", () => {
  const w = new Wait(0);
  assert.equal(w.due(STEP, 60_000, false), false);
  assert.equal(w.due(8 * 3_600_000, 60_000, false), false);
  assert.equal(w.due(8 * 3_600_000 + STEP, 60_000, false), false);
});

test("only a click or a tap ends it", () => {
  assert.equal(endsIt({ type: "pointerdown", button: 0 }), true);
  assert.equal(endsIt({ type: "mousedown", button: 0 }), true);
  for (const e of [{ type: "pointerdown", button: 2 }, { type: "pointerdown", button: 1 }, { type: "pointermove", button: 0 }, { type: "wheel" }, { type: "keydown" }, { type: "keyup" }, { type: "pointerup", button: 0 }, { type: "visibilitychange" }]) assert.equal(endsIt(e), false, e.type);
});

test("the settings take the minutes there are, and the nearest for another number", () => {
  assert.deepEqual([1, 5, 10, 30, 0, 7, 15, 25, 60, "10", undefined].map(minutesOf), [1, 5, 10, 30, 1, 5, 10, 30, 30, 5, 5]);
  assert.deepEqual([5, 10, 15, 7, "5", undefined].map(everyOf), [5, 10, 15, 10, 10, 10]);
  const all = NAMES.map(([n]) => n);
  assert.deepEqual([outOf(["lava", "gone"]), outOf(all), outOf("lava"), outOf(undefined)], [["lava"], [], [], []], "at least one stays");
});

// ---- Which scene ----

test("the order is mixed, has every scene, and none comes back before the others were there", () => {
  const all = ["a", "b", "c", "d", "e", "f"], by = [0.5, 0.1, 0.9, 0.3, 0.7, 0.2];
  const mixed = rounds(all, () => by.shift());
  assert.equal(Array.from({ length: 8 }, mixed).join(""), "bfdaecbf");
  const next = rounds(all), came = Array.from({ length: 60 }, next);
  for (let i = 0; i + 6 <= came.length; i++) assert.equal(new Set(came.slice(i, i + 6)).size, 6);
});

// ---- How a scene comes in ----

test("each entrance takes 1.8 to 2.5 seconds, and the page is gone before the end", () => {
  for (const [name, { ms, full }] of Object.entries(ENTER)) assert.ok(ms >= 1800 && ms <= 2500 && full > 0.4 && full < 1, name);
});

test("the page starts at rest and only turns, shrinks and leans on its way into the black hole", () => {
  assert.deepEqual(Object.values(pull(0)).map(Math.abs), [0, 1, 0, 0]);
  assert.match(pulled(0.5), /^perspective\(125vh\) rotateZ\(-0\.\d+rad\) rotateX\(0\.\d+rad\) rotateZ\(-\d\.?\d*rad\) scale\(0\.\d+\)$/);
  for (let k = 0; k < 1; k += 0.05) assert.ok(pull(k + 0.05).size <= pull(k).size && pull(k + 0.05).turn < pull(k).turn);
});

// ---- When it draws ----

/** A window, a page and a graphics card that only count what is asked of them. */
function stage() {
  const calls = {}, heard = {}, frames = new Map(), card = { getProgramParameter: () => true }, page = { pulls: 0, covered: 0, plain: 0 }, sizes = [], comes = [], gones = [], set = {};
  let id = 0, t = 1000, asked = 0;
  const timers = new Map();
  card.texImage2D = (...a) => { if (a.length === 9) sizes.push(`${a[3]} x ${a[4]}`); };
  card.getUniformLocation = (_, name) => name;
  card.uniform1f = (name, v) => { set[name] = v; if (name === "come") comes.push(v); if (name === "gone") gones.push(v); };
  card.uniform2f = (name, ...v) => { set[name] = v; };
  const gl = new Proxy({}, { get: (_, k) => (/^[A-Z]/.test(k) ? k : card[k] ?? (() => { calls[k] = (calls[k] ?? 0) + 1; return gl; })) });
  const ear = { addEventListener: (type, f, { signal }) => { heard[type] = f; signal.addEventListener("abort", () => delete heard[type]); } };
  const canvas = (ctx = gl) => ({ ...ear, dataset: {}, style: {}, getContext: () => ctx });
  Object.assign(globalThis, {
    window: ear, devicePixelRatio: 1,
    document: { documentElement: { clientWidth: 390, clientHeight: 844 }, createElement: () => canvas({ fillRect() {}, fillText() {} }) },
    requestAnimationFrame: (f) => (asked++, frames.set(++id, f), id), cancelAnimationFrame: (n) => frames.delete(n),
    setTimeout: (f, ms) => (timers.set(++id, { f, at: t + ms }), id), clearTimeout: (n) => timers.delete(n),
  });
  /** Lets this time go by, 60 frames a second, and says how many pictures were drawn. */
  const run = (ms, step = 1000 / 60) => {
    const from = calls.drawArrays ?? 0;
    for (let i = Math.round(ms / step); i > 0; i--) { t += step; for (const [n, { f, at }] of [...timers]) if (at <= t) { timers.delete(n); f(); } const now = [...frames.values()]; frames.clear(); for (const f of now) f(t); }
    return ((calls.drawArrays ?? 0) - from) / 3; // three steps for each picture
  };
  /** The same, and says how many frames were asked for. */
  const asks = (ms, step) => { const from = asked; run(ms, step); return asked - from; };
  return { calls, heard, frames, timers, card, page, sizes, comes, gones, set, canvas, run, asks, skip: (s) => (t += s * 1000), under: { pull: () => page.pulls++, covered: () => page.covered++, plain: () => page.plain++ } };
}
/** One scene by name, as the checks ask for it. */
const only = (name, come = null, gone = null) => Object.assign(globalThis, { T: {}, localStorage: { getItem: (k) => ({ "idle.scene": name, "idle.come": come, "idle.gone": gone })[k] ?? null } });
const any = () => { delete globalThis.T; };

test("every frame while a scene comes in, also on battery, then 60 pictures a second, 15 on battery", () => {
  const { calls, page, comes, canvas, run, under } = stage(), c = canvas(), film = scenes(c, under);
  film.slow = true;
  assert.equal(run(1000), 60);
  assert.ok(comes[0] === 0 && comes.every((v, i) => !i || v > comes[i - 1]), "the number only grows");
  run(1600);
  assert.equal(comes.at(-1), 1);
  assert.deepEqual([page.covered, page.plain], [1, 0]);
  assert.equal(run(1000), 15);
  film.slow = false; run(100);
  assert.equal(run(1000), 60);
  assert.deepEqual([c.width, c.height, c.style.width], [392, 846, "392px"]); // a little over the edge, one pixel for one pixel
  assert.equal(calls.scissor, undefined);
});

test("between the pictures nothing is asked for: as many frames as pictures, on a screen with 60 and with 120", () => {
  for (const hz of [60, 120]) {
    const { canvas, asks, run, under } = stage(), film = scenes(canvas(), under);
    assert.ok(asks(1000, 1000 / hz) >= hz - 1, "the entrance has every frame");
    run(3000, 1000 / hz);
    assert.ok(Math.abs(asks(10_000, 1000 / hz) - 600) <= 4, `plugged in, ${hz}`);
    film.slow = true;
    run(200, 1000 / hz);
    const from = asks(10_000, 1000 / hz);
    assert.ok(Math.abs(from - 150) <= 2, `on battery, ${hz}: ${from}`);
  }
});

// ---- When it ends ----

test("a scene never ends by itself, and after a dark screen it goes on", () => {
  const { frames, timers, canvas, run, asks, under } = stage(), film = scenes(canvas(), under);
  run(4000);
  film.still(true); // the screen is dark or locked
  assert.equal(asks(10_000), 0);
  film.still(false);
  assert.equal(run(1000), 60);
  assert.ok(frames.size + timers.size > 0);
});

test("where nobody sees it a scene stands still, and it goes on from where it was", () => {
  const { set, frames, timers, canvas, run, asks, under } = stage(), film = scenes(canvas(), under);
  run(4000);
  const at = set.time;
  film.still(true);
  assert.deepEqual([asks(60_000), run(1000), frames.size, timers.size], [0, 0, 0, 0]);
  film.still(false);
  run(1000 / 60);
  assert.ok(set.time - at < 0.05, `${at} to ${set.time}`);
  assert.equal(run(1000), 60);
  const b = stage(), way = scenes(b.canvas(), b.under);
  b.run(4000);
  way.still(true);
  let over = 0;
  way.leave(0, 0, 1, () => over++); // the way back plays all the same
  b.run(1000);
  assert.equal(over, 1);
});

test("only the black hole moves the page, and not any more once it is covered", () => {
  for (const name of Object.keys(ENTER)) {
    only(name);
    const { page, canvas, run, under } = stage();
    scenes(canvas(), under);
    run(ENTER[name].ms * ENTER[name].full - 100);
    assert.deepEqual([page.covered, page.pulls > 60], [0, name === "hole"], name);
    run(200);
    const pulls = page.pulls;
    assert.equal(page.covered, 1, name);
    run(2000);
    assert.deepEqual([page.covered, page.pulls], [1, pulls], name);
  }
  any();
});

test("a card that is too slow gets fewer points, and all of them again once it keeps up", () => {
  only("waves");
  const { set, page, canvas, run, under } = stage(), c = canvas();
  scenes(c, under);
  run(300, 1000 / 120);
  run(500, 1000 / 60);
  const all = c.width, signs = set.grid;
  run(200, 20); // a screen that goes from 120 to 50 by itself is not slow
  assert.equal(c.width, all);
  run(700, 40);
  assert.equal(c.width, Math.ceil(392 * 0.75));
  assert.deepEqual([set.grid, set.size[0]], [signs, c.width], "the signs keep their places");
  run(2000, 1000 / 60);
  assert.equal(c.width, Math.ceil(392 * 0.75), "not at once");
  run(7000, 1000 / 60);
  assert.deepEqual([c.width, page.covered], [all, 1]);
  any();
});

test("one late picture now and then changes nothing", () => {
  only("waves");
  const { canvas, run, under } = stage(), c = canvas();
  scenes(c, under);
  run(200);
  const all = c.width;
  for (let i = 0; i < 20; i++) { run(500); run(40, 40); }
  assert.equal(c.width, all);
  any();
});

test("a scene stays as long as Settings says, the first one can be named, and one that was taken out never comes", () => {
  const { canvas, run, skip, under } = stage(), c = canvas(), out = ["waves", "hole", "lava", "storm"], came = new Set();
  scenes(c, under, { first: "waves", every: 5, out });
  run(4000);
  assert.equal(c.dataset.scene, "waves");
  for (let i = 0; i < 9; i++) { skip(5 * 60); run(7000); came.add(c.dataset.scene); }
  assert.deepEqual([...came].sort(), ["aurora", "hills", "jelly"]);
  const b = stage(), one = b.canvas();
  scenes(one, b.under, { only: "jelly" });
  b.run(4000); b.skip(LAST); b.run(7000);
  assert.equal(one.dataset.scene, "jelly");
});

test("in a card what lies under it is seen alone first, then the scene comes over it from the start", () => {
  only("waves");
  const { comes, page, canvas, run, under } = stage();
  scenes(canvas(), under, { only: "waves", after: 900 });
  run(850);
  assert.deepEqual([comes.length, page.covered], [0, 0], "nothing is drawn yet");
  run(200);
  assert.ok(comes[0] < 0.05, `it begins at ${comes[0]}`);
  run(3000);
  assert.deepEqual([comes.at(-1), page.covered], [1, 1]);
  any();
});

test("when the page stands still for a moment the entrance goes on from where it was", () => {
  const { comes, canvas, run, skip, under } = stage();
  scenes(canvas(), under);
  run(500);
  const was = comes.at(-1);
  skip(5); run(1000 / 60);
  assert.ok(comes.at(-1) - was < 0.06, `${was} to ${comes.at(-1)}`);
});

test("the end in the middle of an entrance stops it at once: the page is not covered or moved after it", () => {
  only("hole");
  const { calls, heard, frames, page, canvas, run, under } = stage(), film = scenes(canvas(), under);
  run(900);
  film.rest();
  const pulls = page.pulls;
  assert.equal(run(3000), 0);
  assert.deepEqual([page.pulls, page.covered, page.plain, frames.size, Object.keys(heard)], [pulls, 0, 0, 0, []]);
  film.stop();
  assert.equal(calls.loseContext, 1);
  any();
});

test("a scene that ended while it stood still never draws again, also when Windows says late that it is seen", () => {
  for (const end of ["stop", "rest"]) {
    const { frames, timers, canvas, run, asks, under } = stage(), film = scenes(canvas(), under);
    run(4000);
    film.still(true);
    film[end]();
    film.still(false); // the answer that was on its way when the card went
    assert.equal(film.leave(0, 0, 1, () => {}), false, "and it has no way back, so the caller fades");
    assert.deepEqual([asks(1000), run(1000), frames.size, timers.size], [0, 0, 0, 0], end);
  }
});

test("a check can hold one entrance at one number, the app cannot", () => {
  only("jelly", "0.4");
  const a = stage(), c = a.canvas();
  scenes(c, a.under);
  a.run(5000);
  assert.deepEqual([c.dataset.scene, a.comes.at(-1), a.page.covered], ["jelly", 0.4, 0]);
  any();
  const b = stage();
  scenes(b.canvas(), b.under);
  b.run(5000);
  assert.equal(b.comes.at(-1), 1);
});

const TEN = 600;
test("another scene after 10 minutes, over the one before it, which goes on until the next is built", () => {
  const { calls, heard, card, page, comes, sizes, canvas, run, skip, under } = stage(), c = canvas(), film = scenes(c, under);
  run(3000);
  const first = c.dataset.scene;
  skip(TEN - 2); run(1000);
  assert.equal(c.dataset.scene, first); // the change is 3 seconds after ten minutes, when the storm has no flash
  run(3500);
  assert.notEqual(c.dataset.scene, first);
  assert.ok(comes.lastIndexOf(0) > 0, "it comes in as well");
  run(3000);
  assert.equal(run(1000), 60);

  // While the card is busy with the next one it is asked nothing else; one that it cannot build is left out.
  const now = c.dataset.scene;
  card.getProgramParameter = (_, what) => what === "LINK_STATUS" && assert.fail("this holds up the page");
  skip(TEN); run(4000);
  assert.deepEqual([c.dataset.scene, run(1000)], [now, 60]);
  let asked = 0;
  card.getProgramParameter = (_, what) => what !== "LINK_STATUS" || asked++ > 0;
  run(1000);
  assert.notEqual(c.dataset.scene, now);
  card.getProgramParameter = () => true;
  assert.deepEqual([page.covered, page.plain], [1, 0], "the page is asked once");

  let kept = false;
  heard.webglcontextlost({ preventDefault: () => (kept = true) });
  assert.ok(kept, "without this the context never comes back");
  assert.equal(run(1000), 0);
  const made = calls.createProgram;
  heard.webglcontextrestored();
  assert.equal(calls.createProgram - made, 4); // the signs, their light, one scene and its way back again
  run(3000);
  assert.equal(run(1000), 60);

  // One sign for each cell, and the cell is the same in every scene: 4 x 6 here.
  for (let i = 0; i < 6; i++) { skip(TEN); run(7000); }
  assert.deepEqual([...new Set(sizes)], ["98 x 141"]);

  film.stop();
  assert.deepEqual([run(1000), calls.loseContext, Object.keys(heard)], [0, 1, []]);
});

test("no scene can start: the plain fade, once, and no error", () => {
  const none = stage();
  scenes(none.canvas(null), none.under).stop();
  assert.equal(none.page.plain, 1); // no WebGL

  const broken = stage();
  broken.card.getProgramParameter = (_, what) => what !== "LINK_STATUS"; // no scene can be built: once round, then black
  scenes(broken.canvas(), broken.under);
  assert.equal(broken.run(1000), 0);
  assert.deepEqual([broken.frames.size, broken.page.plain, broken.page.covered], [0, 1, 0]);

  const slow = stage(); // it takes long: black after 2.5 seconds, and the scene comes out of the black
  slow.card.getProgramParameter = () => false;
  scenes(slow.canvas(), slow.under);
  slow.run(2300);
  assert.equal(slow.page.plain, 0);
  slow.run(500);
  assert.equal(slow.page.plain, 1);
  slow.card.getProgramParameter = () => true;
  slow.run(3000);
  assert.deepEqual([slow.run(1000), slow.page.plain, slow.page.covered, slow.comes.at(-1)], [60, 1, 0, 1]);

  const lost = stage(); // the card goes away in the middle of an entrance
  scenes(lost.canvas(), lost.under);
  lost.run(500);
  lost.heard.webglcontextlost({ preventDefault() {} });
  assert.deepEqual([lost.page.plain, lost.run(1000)], [1, 0]);
});

// ---- How a scene lets the page through again ----

test("each scene has its own way back, in 450 to 700 ms", () => {
  assert.deepEqual(Object.keys(LEAVE), Object.keys(ENTER));
  assert.equal(new Set(Object.keys(ENTER).map((name) => LEAVES[name])).size, 7);
  for (const [name, ms] of Object.entries(LEAVE)) assert.ok(ms >= 450 && ms <= 700, name);
});

test("the page comes out of the black hole from where it was, and stands at half of the way", () => {
  assert.deepEqual([unpull(0.6, 0), unpull(0.6, 0.5), unpull(0.6, 1)], [0.6, 0, 0]);
  for (let k = 0; k < 0.44; k += 0.05) assert.ok(unpull(0.6, k + 0.05) < unpull(0.6, k));
});

test("a press lets the page through at every frame, also on battery, for its time, and says once that it is over", () => {
  for (const [name, ms] of Object.entries(LEAVE)) {
    only(name);
    const { gones, set, frames, canvas, run, under } = stage(), film = scenes(canvas(), under);
    film.slow = true;
    run(4000);
    let over = 0;
    assert.equal(film.leave(195, 844, 1, () => over++), true, name);
    assert.equal(film.leave(0, 0, 1, () => assert.fail("twice")), false);
    assert.equal(run(ms - 60), Math.round((ms - 60) / (1000 / 60)), name);
    assert.ok(gones[0] > 0 && gones[0] < 0.05 && gones.every((v, i) => !i || v > gones[i - 1]), "it moves from the first picture on");
    assert.deepEqual([over, set.solid], [0, 1]);
    assert.ok(Math.abs(set.at[0] - 0.23) < 0.01 && Math.abs(set.at[1] - 0.997) < 0.01, `the pressed point, in heights of the window: ${set.at}`);
    run(100);
    assert.deepEqual([over, gones.at(-1), frames.size], [1, 1, 0], name);
  }
  any();
});

test("it takes a third longer at the Calm speed", () => {
  only("waves");
  const { gones, canvas, run, under } = stage(), film = scenes(canvas(), under);
  run(4000);
  film.leave(0, 0, 1.36, () => {});
  run(LEAVE.waves);
  assert.ok(gones.at(-1) > 0.7 && gones.at(-1) < 0.8, String(gones.at(-1)));
  any();
});

test("a press on the way in starts from the picture that is there: no more of the scene, and the page only goes back", () => {
  only("hole");
  const { comes, set, page, canvas, run, under } = stage(), film = scenes(canvas(), under), seen = [];
  under.pull = (transform) => { page.pulls++; seen.push(+transform.match(/scale\((.+)\)/)[1]); };
  run(1200);
  const last = seen.at(-1), drawn = comes.length;
  seen.length = 0;
  film.leave(100, 100, 1, () => {});
  run(LEAVE.hole + 50);
  assert.equal(comes.length, drawn, "the scene itself is not counted any more");
  assert.ok(seen[0] >= last && seen[0] - last < 0.05 && seen.every((v, i) => !i || v >= seen[i - 1]) && seen.at(-1) === 1, `${last} then ${seen}`);
  assert.deepEqual([set.solid, page.covered, page.plain], [0, 0, 0]);
  any();
});

test("in the change to the next scene and out of the black nothing of the page showed: the way back starts all dark", () => {
  const change = stage(), film = scenes(change.canvas(), change.under);
  change.run(3000);
  change.skip(LAST + 1); change.run(1000);
  assert.ok(change.comes.at(-1) < 1, "in the middle of the change");
  assert.equal(film.leave(10, 10, 1, () => {}), true);
  change.run(100);
  assert.equal(change.set.solid, 1);

  const black = stage();
  black.card.getProgramParameter = () => false;
  const late = scenes(black.canvas(), black.under);
  black.run(2800);
  assert.deepEqual([black.page.plain, late.leave(10, 10, 1, () => {})], [1, false]); // black, with no scene yet: the screen fades
  black.card.getProgramParameter = () => true;
  black.run(500);
  assert.equal(late.leave(10, 10, 1, () => {}), true);
  black.run(100);
  assert.equal(black.set.solid, 1);
});

test("with no picture, no card or no program for it there is no way back, and the screen fades", () => {
  const none = stage();
  assert.equal(scenes(none.canvas(null), none.under).leave(0, 0, 1, () => {}), false);

  const early = stage();
  assert.equal(scenes(early.canvas(), early.under).leave(0, 0, 1, () => {}), false); // before the first frame

  const lost = stage(), film = scenes(lost.canvas(), lost.under);
  lost.run(3000);
  lost.heard.webglcontextlost({ preventDefault() {} });
  assert.equal(film.leave(0, 0, 1, () => {}), false);

  const broken = stage(), scene = scenes(broken.canvas(), broken.under);
  broken.run(3000);
  broken.card.getProgramParameter = (_, what) => what !== "LINK_STATUS";
  assert.equal(scene.leave(0, 0, 1, () => {}), false);
});

test("a new size and a lost card end the way back at once, and a stop leaves nothing running", () => {
  for (const how of ["resize", "webglcontextlost"]) {
    const { heard, frames, canvas, run, under } = stage(), film = scenes(canvas(), under);
    run(3000);
    let over = 0;
    film.leave(0, 0, 1, () => over++);
    run(100);
    heard[how]({ preventDefault() {} });
    assert.deepEqual([over, frames.size, Object.keys(heard)], [1, 0, []], how);
  }
  const { frames, canvas, run, under } = stage(), film = scenes(canvas(), under);
  run(3000);
  film.leave(0, 0, 1, () => assert.fail("it was stopped"));
  run(100);
  film.rest();
  assert.deepEqual([run(2000), frames.size], [0, 0]);
});

test("the way back goes on from where it was when the page stands still, and draws fewer points on a slow card", () => {
  const a = stage(), film = scenes(a.canvas(), a.under);
  a.run(3000);
  film.leave(0, 0, 1, () => {});
  a.run(100);
  const was = a.gones.at(-1);
  a.skip(3); a.run(1000 / 60);
  assert.ok(a.gones.at(-1) - was < 0.25, `${was} to ${a.gones.at(-1)}`);

  const b = stage(), c = b.canvas(), other = scenes(c, b.under);
  b.run(3000, 1000 / 120);
  const all = c.width;
  other.leave(0, 0, 1, () => {});
  b.run(400, 50);
  assert.ok(c.width < all);
});

test("a check can hold the way back at one number, the app cannot", () => {
  only("storm", "0.5", "0.3");
  const { gones, canvas, run, under } = stage(), film = scenes(canvas(), under);
  run(1000);
  let over = 0;
  film.leave(0, 0, 1, () => over++);
  run(3000);
  assert.deepEqual([gones.at(-1), over], [0.3, 0]);
  delete globalThis.T;
  run(LEAVE.storm);
  assert.deepEqual([gones.at(-1), over], [1, 1]);
});
