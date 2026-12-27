import { test, mock } from "node:test";
import assert from "node:assert/strict";
import { holdFirst, swipeAcross } from "../src/lib/calendar/finger.ts";

const page = new EventTarget();
globalThis.addEventListener = page.addEventListener.bind(page);
globalThis.removeEventListener = page.removeEventListener.bind(page);
const pointer = (type, o) => page.dispatchEvent(Object.assign(new Event(type), { pointerId: 1, clientX: 0, clientY: 0 }, o));

test("a finger picks an event up only when it rests on it", () => {
  mock.timers.enable({ apis: ["setTimeout"] });
  const after = (act) => {
    let held = 0;
    holdFirst({ pointerId: 1, clientX: 0, clientY: 0 }, () => held++);
    act();
    mock.timers.tick(1000);
    return held;
  };
  assert.equal(after(() => {}), 1, "a rest");
  assert.equal(after(() => pointer("pointermove", { clientY: 4 })), 1, "a shaky rest");
  assert.equal(after(() => pointer("pointermove", { clientY: 30 })), 0, "a swipe");
  assert.equal(after(() => pointer("pointerup")), 0, "a tap");
  assert.equal(after(() => pointer("pointercancel")), 0, "the page took the finger to scroll");
  assert.equal(after(() => pointer("pointerup", { pointerId: 2 })), 1, "another finger");
  mock.timers.reset();
});

test("a swipe across turns the day, but not from an edge, a scroll or a drag", () => {
  globalThis.window = { innerWidth: 400 };
  let dragging = false;
  const node = new EventTarget(), turns = [];
  swipeAcross(node, { turn: (d) => turns.push(d), busy: () => dragging });
  const touch = (type, x, y) => node.dispatchEvent(Object.assign(new Event(type), { touches: [{ clientX: x, clientY: y }], changedTouches: [{ clientX: x, clientY: y }] }));
  const swipe = (x, dx, dy = 0) => { touch("touchstart", x, 100); touch("touchmove", x + dx, 100 + dy); touch("touchend", x + dx, 100 + dy); };
  swipe(200, -90);
  swipe(200, 90);
  swipe(10, 90); // Android's Back
  swipe(200, 90, 80); // a scroll
  swipe(200, 30); // too short
  dragging = true;
  swipe(200, 90); // an event is being moved
  assert.deepEqual(turns, [1, -1]);
});
