import { test } from "node:test";
import assert from "node:assert/strict";
import { buttonSays, inBell, ring, scanLine, waitsForYou } from "../src/lib/media/scan-logic.ts";

const s = (o) => ({ todo: 5, all: 9000, fresh: false, step: "off", of: "things", done: 0, sum: 0, of_two: true, far: 0, left: 0, away: true, why: "", problem: "", mb: 0, speed: "away", auto: true, ...o });

test("photos that wait are counted, with one button, and the line goes when none does", () => {
  assert.deepEqual(scanLine(s({})), { head: "5 photos not scanned yet.", text: "The search, the groups and People don't know them yet.", press: "Scan them", pause: false });
  assert.equal(scanLine(s({ todo: 1 })).head + scanLine(s({ todo: 1 })).press, "1 photo not scanned yet.Scan it");
  assert.match(scanLine(s({ todo: 50000, fresh: true, mb: 1698 })).text, /No photo leaves this laptop\. First it downloads what it needs, 1\.7 GB, once\.$/);
  assert.equal(scanLine(s({ todo: 0, step: "" })), undefined);
  assert.equal(scanLine(undefined), undefined);
});

test("a few can be scanned now, but not over a game; many can be paused", () => {
  assert.deepEqual(scanLine(s({ step: "wait", why: "battery" })), { head: "5 photos not scanned yet.", text: "Waiting for the charger.", press: "Scan now", pause: false });
  assert.equal(scanLine(s({ step: "wait" })).text, "It begins by itself in a moment.");
  assert.equal(scanLine(s({ step: "wait", why: "game" })).press, "");
  const many = scanLine(s({ step: "wait", todo: 9000, why: "busy" }));
  assert.deepEqual([many.press, many.pause], ["", true]);
});

test("the scan says how far it is", () => {
  assert.equal(scanLine(s({ step: "look" })).head, "Scanning 5 photos.");
  const l = scanLine(s({ step: "look", todo: 9000, done: 1200, sum: 9000, far: 0.179, left: 1560 }));
  assert.deepEqual([l.head, l.text, l.pause, l.far], ["Scanning your photos, 17%.", "What is in them: 1,200 of 9,000. Then who is in them. About 26 hours left while nobody uses the laptop.", true, 0.179]);
  assert.match(scanLine(s({ step: "look", of: "faces", todo: 9000, left: 4 * 1440, away: false })).text, /^Who is in them: 0 of 0\. About 4 days left, much less when nobody uses the laptop\.$/);
  assert.equal(scanLine(s({ step: "wait", todo: 9000, far: 0.5 })).far, 0.5, "the bar stays while it waits");
  assert.equal(scanLine(s({ step: "get", todo: 9000, done: 40 })).far, 0.4);
  assert.equal(scanLine(s({ step: "wait", problem: "No internet." })).press, "Try again");
});

test("the bell speaks when it waits for a press or takes long, not for a few that are done in minutes", () => {
  const shows = (o, pressed = false) => inBell(s(o), pressed), many = { todo: 9000 };
  assert.deepEqual([shows({}), shows({ step: "wait", problem: "No internet." }), shows({ ...many, step: "look" }), shows({ ...many, step: "wait" })], [true, true, true, true]);
  assert.deepEqual([shows({ step: "look" }), shows({ step: "wait" }), shows({ todo: 0, step: "" }), inBell(undefined, true)], [false, false, false, false]);
  assert.equal(shows({ step: "look" }, true), true, "he pressed a moment ago");
  assert.deepEqual([waitsForYou(s({})), waitsForYou(s({ ...many, step: "look" })), waitsForYou(undefined)], [true, false, false], "a scan that runs does not count");
});

test("he sets the speed, and the time is the one of that speed", () => {
  const says = (o) => scanLine(s({ step: "look", todo: 9000, left: 600, ...o })).text;
  assert.match(says({ speed: "cool", away: false }), /About 10 hours left\.$/);
  assert.match(says({ speed: "full", away: true }), /while nobody uses the laptop\.$/);
  assert.match(says({ speed: "away", away: true }), /while nobody uses the laptop\.$/);
  assert.match(says({ speed: "away", away: false }), /much less when nobody uses the laptop\.$/);
  assert.deepEqual([buttonSays(undefined), buttonSays(s({ todo: 0, step: "" })), buttonSays(s({})), buttonSays(s({ todo: 1 })), buttonSays(s({ step: "look", todo: 9000, far: 0.179 })), buttonSays(s({ step: "wait" }))], ["Scan", "Scan", "Scan 5 photos", "Scan 1 photo", "Scanning, 17%", "Scanning"]);
});

test("a long scan shows round the closed bell, and is no message", () => {
  const runs = s({ todo: 40000, step: "look", far: 0.223, left: 1560 }), done = s({ todo: 0, step: "" });
  assert.deepEqual([ring(runs), ring(s({ step: "look" })), ring(s({ todo: 9000 })), ring(done), ring(undefined)], [0.223, undefined, undefined, undefined, undefined], "not a few, not one that waits for a press");
});
