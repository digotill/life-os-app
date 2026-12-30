// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { keyClash, keyLine, partLine, bufferLine, costLine, elapsed } from "../src/lib/pc/capture-logic.ts";
import { GROUPS, flip, shows } from "../src/lib/settings/pill-logic.ts";

const settings = { shot: true, clip: true, record: false, shot_key: "F7", clip_key: "F8", record_key: "F9", seconds: 30, height: 1080, fps: 30, clip_when: "game" };
const live = { taken: [], buffer: "on", recording: null, problem: "", last: null, cpu: 0.5, mb: 250 };
const state = (more = {}, s = {}) => ({ settings: { ...settings, ...s }, keys: [], running: true, ffmpeg: true, state: { ...live, ...more }, shots: "", clips: "", cost: [250, 30], weight: [29, 58] });

test("two features never share a key", () => {
  assert.equal(keyClash(settings, "shot", "F8"), "F8 is already the clip key.");
  assert.equal(keyClash(settings, "clip", "F8"), "");
  assert.equal(keyClash(settings, "clip", "F10"), "");
});

test("a key another program holds is said", () => {
  assert.equal(keyLine(state(), "shot").bad, false);
  assert.match(keyLine(state({ taken: ["F7"] }), "shot").text, /used by another program/);
  assert.match(keyLine({ ...state(), running: false }, "clip").text, /not running/);
  assert.equal(partLine(state()).text, "Shift + F7 for a part of the screen.");
  assert.equal(partLine(state({ taken: ["Shift + F7"] })).bad, true);
  assert.equal(keyLine(state({ taken: ["Shift + F7"] }), "shot").bad, false);
  assert.match(keyLine(state(), "record").text, /once the switch is on/);
});

test("the buffer line and the clock", () => {
  assert.equal(bufferLine(state()), "Ready. Now 0.5% of the processor, 250 MB.");
  assert.equal(bufferLine(state({ buffer: "starting" })), "Starting…");
  assert.equal(bufferLine(state({ buffer: "waiting" })), "Waits for a game.");
  assert.equal(bufferLine(state({}, { clip: false })), "");
  assert.equal(costLine(state(), "shot"), "Costs a game nothing.");
  assert.equal(costLine(state(), "clip"), "A game runs about 8% slower. 250 MB of memory. 29 MB a clip.");
  assert.equal(costLine(state(), "record"), "Like a clip, while it records. 58 MB a minute.");
  assert.equal(elapsed(1000, 76500), "1:15");
});

test("the pill shows all until a group goes, and the others stay as they are", () => {
  const events = GROUPS.find((g) => g.label === "Events"), timer = GROUPS.find((g) => g.label === "Timer");
  const off = flip({ timer: false }, events);
  assert.deepEqual(off, { timer: false, event: false, birthday: false });
  assert.deepEqual([shows({}, events), shows(off, events), shows(off, timer), shows({ event: false }, events)], [true, false, false, true]);
  assert.deepEqual(flip(off, events), { timer: false, event: true, birthday: true });
  assert.equal(new Set(GROUPS.flatMap((g) => g.kinds)).size, 11);
});
