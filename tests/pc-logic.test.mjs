// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { keyClash, keyLine, partLine, bufferLine, costLine, elapsed } from "../src/lib/pc/capture-logic.ts";

const settings = { shot: true, clip: true, record: false, shot_key: "F7", clip_key: "F8", record_key: "F9", seconds: 30, height: 1080, fps: 30, mic: false, clip_when: "game" };
const live = { taken: [], buffer: "on", recording: null, problem: "", last: null, cpu: 0.5, mb: 250 };
const state = (more = {}, s = {}) => ({ settings: { ...settings, ...s }, keys: [], running: true, ffmpeg: true, state: { ...live, ...more }, shots: "", clips: "", cost: [250, 30] });

test("two features never share a key", () => {
  assert.equal(keyClash(settings, "shot", "F8"), "F8 is already the clip key.");
  assert.equal(keyClash(settings, "clip", "F8"), "");
  assert.equal(keyClash(settings, "clip", "F10"), "");
});

test("a key another program holds is said", () => {
  assert.equal(keyLine(state(), "shot").bad, false);
  assert.match(keyLine(state({ taken: ["F7"] }), "shot").text, /used by another program/);
  assert.match(keyLine({ ...state(), running: false }, "clip").text, /not running/);
  assert.equal(partLine(state()).text, "Shift + F7, then drag over the part. Esc stops it.");
  assert.equal(partLine(state({ taken: ["Shift + F7"] })).bad, true);
  assert.equal(keyLine(state({ taken: ["Shift + F7"] }), "shot").bad, false);
  assert.match(keyLine(state(), "record").text, /once the switch is on/);
});

test("the buffer line and the clock", () => {
  assert.equal(bufferLine(state()), "Ready: the last 30 seconds are kept. Right now it takes 0.5% of the processor and 250 MB.");
  assert.equal(bufferLine(state({ buffer: "starting" })), "Starting…");
  assert.equal(bufferLine(state({ buffer: "waiting" })), "No game is running, so nothing is recorded.");
  assert.equal(bufferLine(state({}, { clip: false })), "");
  assert.match(costLine(state()), /^About 250 MB of memory with these settings, and 30 MB more/);
  assert.equal(elapsed(1000, 76500), "1:15");
});
