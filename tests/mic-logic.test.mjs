// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { added, BARS, LONGEST, louder, QUIET } from "../src/lib/mind/mic-logic.ts";

test("spoken words go after what the box has", () => {
  assert.equal(added("", "what is on today"), "what is on today");
  assert.equal(added("Tell me", "what is on today"), "Tell me what is on today");
  assert.equal(added("Tell me\n", "what"), "Tell me\nwhat");
  assert.equal(added("Tell me ", ""), "Tell me ");
});

test("the newest loudness is on the right, from 0 to 1", () => {
  const bars = [0.2, 5, -1, NaN].reduce(louder, QUIET);
  assert.deepEqual(bars, [0, 0.2, 1, 0, 0]);
  assert.equal(QUIET.length, BARS);
});

test("the page and the microphone stop at the same time", () => {
  const ear = readFileSync(new URL("../src-tauri/src/dictation/ear.rs", import.meta.url), "utf8");
  assert.equal(+/LONGEST: Duration = Duration::from_secs\((\d+)\)/.exec(ear)[1], LONGEST);
});
