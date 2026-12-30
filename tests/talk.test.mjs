import { test } from "node:test";
import assert from "node:assert/strict";
import { Cut, Ear, LONGEST, PAUSE, plain, sentences, WAIT } from "../src/lib/mind/talk-logic.ts";

const STEP = 33;
/** Feeds the ear a talk: pairs of loudness and seconds. The answer and when it came. */
function hear(parts) {
  const ear = new Ear();
  let now = 1000;
  const from = now;
  for (const [level, secs] of parts) for (let n = 0; n < (secs * 1000) / STEP; n++, now += STEP) {
    const l = typeof level === "function" ? level(n) : level, r = ear.feed(l, now);
    if (r) return [r, now - from];
  }
  return ["", now - from];
}
const voice = (n) => 0.55 + 0.15 * Math.sin(n * 1.7);

test("a question ends with the pause after it, in a quiet and in a loud room", () => {
  for (const room of [0.02, 0.2, 0.35]) {
    const [r, at] = hear([[room, 1], [voice, 2], [room, 4]]);
    assert.equal(r, "end", `room ${room}`);
    assert.ok(at > 3000 + PAUSE - 100 && at < 3000 + PAUSE + 500, `room ${room}: ${at}`);
  }
});
test("a breath between words does not end it", () => {
  assert.equal(hear([[0.05, 0.5], [voice, 1], [0.05, 0.8], [voice, 1], [0.05, 0.9]])[0], "");
});
test("who speaks at once is heard, as the zeros of an opening microphone are no silence", () => {
  assert.equal(hear([[0, 0.3], [voice, 1.5], [0.05, 2]])[0], "end");
});
test("a knock is no word, and without one nobody asks", () => {
  const [r, at] = hear([[0.05, 1], [0.8, 0.1], [0.05, 9]]);
  assert.equal(r, "none");
  assert.ok(Math.abs(at - WAIT) < 100);
  assert.equal(hear([[0, 10]])[0], "none", "a microphone that is off");
});
test("nobody talks for ever", () => assert.ok(Math.abs(hear([[(n) => (n % 30 < 3 ? 0.05 : voice(n)), 70]])[1] - LONGEST) < 100));

/** He speaks; `echo` says what of it arrives at the microphone; `person` speaks over it. When it cuts in, after how many ms. */
function over(echo, person = () => 0) {
  const cut = new Cut();
  for (let n = 0, now = 5000; n < 300; n++, now += STEP) {
    const out = n % 40 < 30 ? 0.6 + 0.15 * Math.sin(n / 2) : 0;
    cut.says(out, now);
    if (cut.hears(Math.max(echo(out, n), person(n)), now)) return n * STEP;
  }
  return -1;
}
test("his own voice from the loudspeaker does not stop him", () => {
  assert.equal(over(() => 0.03), -1, "headphones");
  let late = [];
  const room = (less) => (out) => { late.push(out); return Math.max(0.05, (late.at(-4) ?? 0) - less); };
  for (const less of [0.4, 0.2, 0, -0.08]) { late = []; assert.equal(over(room(less)), -1, `echo less ${less}`); }
});
test("a person who speaks over him stops him within a third of a second", () => {
  for (const less of [0.6, 0.35, 0.2]) {
    const at = over((out) => Math.max(0.03, out - less), (n) => (n > 100 && n < 130 ? 0.95 : 0));
    assert.ok(at > 3300 && at < 3700, `echo less ${less}: ${at}`);
  }
});

test("whole sentences go out as they are written, each once", () => {
  const all = "The limit is 30 mph. Slow down, e.g. near a school!\n- Look twice. It costs £3.40";
  let to = 0;
  const said = [];
  for (let n = 1; n <= all.length; n += 7) { const r = sentences(all.slice(0, n), to, false); to = r.to; said.push(...r.said); }
  said.push(...sentences(all, to, true).said);
  assert.deepEqual(said, ["The limit is 30 miles an hour.", "Slow down, for example near a school!", "Look twice.", "It costs 3 pounds 40"]);
});
test("numbers with a point and numbered lines stay whole, code is not read out", () => {
  assert.deepEqual(sentences("It is 1.5 times.\n1. First thing.\n```js\nlet a = 1. ;\n```\nDone.", 0, true).said, ["It is 1.5 times.", "First thing.", "Done."]);
  assert.deepEqual(sentences("Look:\n```js\nlet a", 0, false).said, ["Look:"]);
  assert.deepEqual(sentences("** \n", 0, true).said, []);
});
test("signs become words", () => {
  assert.equal(plain("**Stop** at 13:05, [the rule](https://x.y/z) says 96 m & 5%"), "Stop at 13 oh 5, the rule says 96 metres and 5 percent");
  assert.equal(plain("Não é 50 km/h, são 5%"), "Não é 50 quilómetros por hora, são 5 por cento");
});
