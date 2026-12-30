// Hazard perception practice: the points, and that the clips are fair. Run: node --test tests/theory-hazard.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { clipScore, onLine, parts, pattern, score } from "../src/lib/life/theory/hazard/score.ts";
import { CLIPS, own, shows, where } from "../src/lib/life/theory/hazard/clips.ts";
import { gone, place, speed } from "../src/lib/life/theory/hazard/move.ts";
import { SIZE } from "../src/lib/life/theory/hazard/shapes.ts";
import { spot } from "../src/lib/life/theory/hazard/scene.ts";

const near = (a, b, d = 1e-6) => assert.ok(Math.abs(a - b) <= d, `${a} is not ${b}`);

test("points: five equal parts, 5 to 1, and nothing outside", () => {
  const h = { from: 10, to: 15 };
  assert.deepEqual([9.99, 10, 10.99, 11, 12.5, 13, 14.99, 15].map((t) => score([t], h)), [0, 5, 5, 4, 3, 2, 1, 0]);
  assert.equal(score([], h), 0);
  assert.equal(score([3, 12.2, 10.4, 20], h), 5, "the best one counts, a click elsewhere costs nothing");
  const p = parts({ from: 18.8, to: 23 });
  assert.deepEqual(p.map((x) => x.points), [5, 4, 3, 2, 1]);
  for (const x of p) assert.equal(score([(x.from + x.to) / 2], { from: 18.8, to: 23 }), x.points);
});

test("clicking all the time or like a clock gives 0, a few quick clicks do not", () => {
  const h = [{ from: 10, to: 15 }], many = Array.from({ length: 13 }, (_, i) => i * 2 + (i % 3) * 0.5);
  assert.equal(pattern([10.1, 10.3, 10.6]), false);
  assert.equal(pattern([3, 3.2, 10.1, 10.4, 10.6, 17, 24.5]), false);
  assert.equal(pattern([10, 10.25, 10.5, 10.75, 11]), false, "five quick ones for one hazard");
  assert.equal(pattern(many), true);
  assert.equal(pattern([10, 10.2, 10.4, 10.6, 10.8, 11, 11.2]), true, "a burst");
  assert.equal(pattern([2, 5, 8.1, 11, 14]), true, "an even beat");
  assert.equal(pattern([2, 3, 8.1, 11, 19]), false);
  assert.deepEqual(clipScore(many, h), { points: [0], pattern: true });
  assert.deepEqual(clipScore([10.5, 30.2], [...h, { from: 30, to: 32 }]), { points: [5, 5], pattern: false });
});

test("the line of a clip runs from 0 to 1, never back, and the hazard gets its room", () => {
  const h = [{ from: 11, to: 15 }, { from: 29, to: 32 }];
  near(onLine(0, 39, h), 0); near(onLine(39, 39, h), 1);
  for (let t = 0, x = -1; t <= 39; t += 0.25) { const y = onLine(t, 39, h); assert.ok(y > x); x = y; }
  near(onLine(15, 39, h) - onLine(11, 39, h) + onLine(32, 39, h) - onLine(29, 39, h), 0.6);
});

test("the way done is the sum of the speed, and a car on a way keeps its length", () => {
  const go = [[2, 10], [4, 0], [6, 0], [8, 4]];
  near(gone(go, 2), 20); near(gone(go, 4), 30); near(gone(go, 6), 30); near(gone(go, 9), 38);
  let sum = 0; for (let t = 0; t < 8; t += 0.001) sum += speed(go, t) * 0.001;
  near(sum, gone(go, 8), 0.02);
  near(place([[0, 0], [0, 10], [10, 10]], 1, 0, 2.5, 40).yaw, Math.PI / 2, 1e-6);
});

test("twelve clips of 25 to 40 seconds, one hazard each and two in one of them", () => {
  assert.equal(CLIPS.length, 12);
  assert.equal(new Set(CLIPS.map((c) => c.id)).size, 12);
  assert.deepEqual(CLIPS.map((c) => c.hazards.length).sort(), [...Array(11).fill(1), 2]);
  for (const c of CLIPS) {
    assert.ok(c.length >= 25 && c.length <= 40, c.id);
    for (const h of c.hazards) {
      assert.ok(h.from >= 5 && h.to > h.from + 2 && h.to < h.from + 5 && h.to + 2 < c.length, c.id);
      for (const id of h.who) assert.ok(c.actors.some((a) => a.id === id), `${c.id} ${id}`);
    }
  }
});

test("our car gives no hint: it slows down only after the hazard has started, and before it is over", () => {
  for (const c of CLIPS) for (const [i, h] of c.hazards.entries()) {
    const v = own(c, h.from).v, since = i ? c.hazards[i - 1].to + 11 : 0; // after the first of two it picks up speed again
    for (let t = Math.max(since, 1); t <= h.from + 0.3; t += 0.1) assert.ok(own(c, t).v >= v - 0.1, `${c.id} slows down at ${t.toFixed(1)}`);
    assert.ok(own(c, h.to).v < v * 0.88, `${c.id} does not slow down for it`);
  }
});

test("the hazard is in the picture when it starts", () => {
  for (const c of CLIPS) for (const h of c.hazards) {
    const r = spot(c, h, h.from + 0.15, 1600, 1000);
    assert.ok(r && r.x > 0 && r.x < 1600 && r.rx < 700, c.id);
  }
});

test("nobody runs into anybody", () => {
  const rect = (x, s, yaw, l, w) => [[-l, -w], [l, -w], [l, w], [-l, w]].map(([a, b]) => [x + b * Math.cos(yaw) + a * Math.sin(yaw), s + a * Math.cos(yaw) - b * Math.sin(yaw)]);
  const over = (A, B) => ![A, B].some((P) => P.some((p, i) => {
    const q = P[(i + 1) % 4], n = [q[1] - p[1], p[0] - q[0]], on = (Q) => Q.map((r) => r[0] * n[0] + r[1] * n[1]), a = on(A), b = on(B);
    return Math.max(...a) < Math.min(...b) || Math.max(...b) < Math.min(...a);
  }));
  for (const c of CLIPS) for (let t = 0; t <= c.length; t += 0.1) {
    const me = own(c, t), us = rect(me.x, me.s - 0.6, 0, 2.2, 1);
    const cars = c.actors.flatMap((a) => {
      if (!shows(a, t)) return [];
      const p = where(a, t), z = SIZE[a.kind];
      assert.ok([p.x, p.s, p.yaw].every(Number.isFinite), `${c.id} ${a.id ?? a.kind}`);
      return Math.abs(p.s - me.s) < 200 ? [{ a, r: rect(p.x, p.s, p.yaw, z[0], z[1]) }] : [];
    });
    for (const [i, { a, r }] of cars.entries()) {
      assert.ok(!over(us, r), `${c.id}: we hit ${a.id ?? a.kind} at ${t.toFixed(1)}`);
      if (a.kind === "person") continue; // someone gets out of a car, and two people pass on the pavement
      for (const o of cars.slice(i + 1)) if (o.a.kind !== "person") assert.ok(!over(r, o.r), `${c.id}: ${a.id ?? a.kind} and ${o.a.id ?? o.a.kind} at ${t.toFixed(1)}`);
    }
  }
});
