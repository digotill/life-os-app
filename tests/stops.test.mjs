import test from "node:test";
import assert from "node:assert/strict";
import { alone, read, stopsOf } from "../scripts/e2e/stops-read.mjs";

// The film of a press, in microseconds: `due` are the pictures the browser asked for, and what it says of each.
const mark = (name, ts) => ({ name, ts, cat: "blink.user_timing", ph: "R", pid: 1, tid: 1 }), draw = (ts) => ({ name: "DrawFrame", ts, ph: "I", pid: 1, tid: 2 });
const due = (n, ts, state, seen = false) => ({ name: "PipelineReporter", ph: "b", pid: 1, tid: 2, ts, args: { frame_reporter: { frame_sequence: n, state: `STATE_${state}`, affects_smoothness: seen } } });
const work = (name, ts, dur, args) => ({ name, ph: "X", pid: 1, tid: 1, ts, dur, tdur: dur, args });
const film = (...more) => [mark("press", 1000), draw(17000), mark("comes", 20000), draw(33000), draw(133000), mark("rests", 140000), draw(149000), ...more];

test("a gap in which nothing had changed is no fault", () => {
  const e = film(due(1, 50000, "NO_UPDATE_DESIRED"), due(2, 66000, "NO_UPDATE_DESIRED"));
  assert.equal(stopsOf(e).all[0].lost, 0);
  assert.match(read(e).join("\n"), /100 ms at 32, while it moves: no fault, nothing had changed \(2 times\)/);
});
test("a lost picture is a stop, also when its other half was told as unchanged, and names its work", () => {
  const e = film(due(1, 50000, "NO_UPDATE_DESIRED"), due(1, 50000, "DROPPED", true), due(2, 66000, "DROPPED", true), due(2, 66000, "PRESENTED_ALL"),
    work("FunctionCall", 40000, 60000, { data: { functionName: "slow", url: "http://a/b/c.js", lineNumber: 3, columnNumber: 7 } }), work("Layout", 50000, 30000, {}));
  const s = read(e).join("\n");
  assert.match(s, /pictures lost: 0 before the new page moves, 1 while it moves, 0 after it/);
  assert.match(s, /100 ms at 32, while it moves: 1 lost, page 60/);
  assert.match(s, /30 layout {2}from slow c\.js:3:7/);
});
test("a long piece of work without a lost picture is told as a wait", () => assert.match(read(film(due(1, 50000, "NO_UPDATE_DESIRED"), work("FunctionCall", 40000, 60000, {}))).join("\n"), /waited for the page/));
test("the time alone leaves out what stands inside, and what stands outside of the stop", () => {
  const a = alone([work("a", 0, 100), work("b", 20, 30), work("c", 60, 100)].map((e, i) => (i === 2 ? { ...e, dur: 20 } : e)), 10, 90);
  assert.deepEqual(a.map((n) => [n.e.name, n.us]), [["a", 30], ["b", 30], ["c", 20]]);
});
