import { mock, test } from "node:test";
import assert from "node:assert/strict";
import { registerHooks } from "node:module";

registerHooks({ resolve: (s, c, next) => (s.startsWith("$lib/") ? { url: "data:text/javascript,export const undo = {};", shortCircuit: true } : next(s, c)) });
globalThis.window = new EventTarget();
const { newDay } = await import("../src/lib/shell/typed.ts");

test("a window left open past midnight says once that it is a new day, and after a sleep at the first touch", () => {
  mock.timers.enable({ apis: ["Date", "setInterval"], now: new Date(2026, 11, 23, 23, 59) });
  let days = 0;
  const stop = newDay(() => days++);
  mock.timers.tick(30_000);
  assert.equal(days, 0);
  mock.timers.tick(60_000);
  assert.equal(days, 1);
  mock.timers.tick(3_600_000);
  assert.equal(days, 1, "once for each day");
  mock.timers.setTime(+new Date(2026, 11, 25, 9)); // it slept: no timer ran
  window.dispatchEvent(new Event("pointerdown"));
  assert.equal(days, 2);
  stop();
  mock.timers.setTime(+new Date(2026, 11, 26, 9));
  window.dispatchEvent(new Event("pointerdown"));
  assert.equal(days, 2);
  mock.timers.reset();
});
