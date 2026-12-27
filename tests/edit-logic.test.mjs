import test from "node:test";
import assert from "node:assert/strict";
import { at, auto, back, cut, growth, hits, mirrored, mounted, nextStep, NONE, plain, pulled, pullShaped, shaped, Steps, times, turned, wholeWay, zoomOf } from "../src/lib/media/edit/edit-logic.ts";

const close = (a, b, m = 1e-6) => a.forEach((v, i) => assert.ok(Math.abs(v - b[i]) < m, `${a} and ${b}`));
const with_ = (part) => ({ ...NONE, ...part });

test("a crop and a turn keep every pixel, and a place in the picture lands where it should", () => {
  const e = with_({ turn: 1, frame: { x: 0.5, y: 0, w: 0.5, h: 1 } }), c = cut(80, 60, e);
  assert.deepEqual([c.w, c.h], [30, 80]);
  close(at(c.way, [0, 0]), [30, 0]); // the top left corner of the picture stands at the top right
  close(at(c.way, [80, 0]), [30, 80]);
  close(at(times(back(c.way), c.way), [12, 34]), [12, 34]);
});

test("a leaning picture shows no empty corner", () => {
  for (const tilt of [-45, -10, 3, 45]) {
    const e = with_({ tilt }), way = back(wholeWay(400, 300, e));
    for (const p of [[0, 0], [400, 0], [0, 300], [400, 300]]) { const [x, y] = at(way, p); assert.ok(x > -1e-6 && x < 400 + 1e-6 && y > -1e-6 && y < 300 + 1e-6, `${tilt}: ${x} ${y}`); }
    assert.ok(Math.abs(cut(400, 300, e).w - 400 / growth(400, 300, tilt)) <= 0.5 && Math.abs(zoomOf(cut(400, 300, e).way) - 1) < 1e-9);
  }
});

test("turning and mirroring turn what the eye sees, whatever was done before", () => {
  const first = with_({ flipX: true, tilt: 7, frame: { x: 0.1, y: 0.2, w: 0.3, h: 0.4 } });
  let e = first;
  for (let i = 0; i < 4; i++) e = turned(e, true);
  assert.deepEqual({ ...e, frame: 0 }, { ...first, frame: 0 });
  // a point 10 px from the left and 20 from the top stands 10 from the top after a turn to the right, and 10 from the right after a mirror
  const p = at(back(wholeWay(400, 300, first)), [10, 20]);
  close(at(wholeWay(400, 300, turned(first, true)), p), [280, 10], 25); // it grows a little otherwise when it lies on its side
  close(at(wholeWay(400, 300, mirrored(first, true)), p), [390, 20]);
  close(at(wholeWay(400, 300, mirrored(first, false)), p), [10, 280]);
});

test("a frame of one shape keeps it, inside the picture", () => {
  const r = 1.5, f = shaped({ x: 0.8, y: 0.8, w: 0.2, h: 0.2 }, r), least = { w: 0.1, h: 0.1 };
  close([f.w / f.h, f.x, f.x + f.w], [r, 0, 1]);
  for (const g of ["nw", "n", "ne", "e", "se", "s", "sw", "w"]) for (const [dx, dy] of [[0.3, 0.1], [-0.9, -0.9], [0.9, 0.9], [0, 0.2]]) {
    const p = pullShaped({ x: 0.2, y: 0.3, w: 0.45, h: 0.3 }, g, dx, dy, least, r);
    assert.ok(Math.abs(p.w / p.h - r) < 1e-9 && p.x > -1e-9 && p.y > -1e-9 && p.x + p.w < 1 + 1e-9 && p.y + p.h < 1 + 1e-9 && p.w > 0.09, g + JSON.stringify(p));
  }
});

test("one pull of a slider is one step back", () => {
  const s = new Steps(), a = NONE, b = with_({ much: 1 }), c = with_({ much: 2 }), d = with_({ much: 3 });
  s.note(a, "much", 0); s.note(b, "much", 100); s.note(c, "look", 200);
  assert.equal(s.go(d, "past"), c);
  assert.equal(s.go(c, "past"), a);
  assert.equal(s.go(a, "past"), a);
  assert.equal(s.go(a, "next"), c);
  s.note(c, "", 300);
  assert.equal(s.next.length, 0);
});

test("Auto lifts a dark picture and leaves a good one nearly alone", () => {
  const grey = (f) => Array.from({ length: 1000 }, (_, i) => { const v = f(i / 999); return [v, v, v, 255]; }).flat();
  const dark = auto(grey((x) => 10 + x * 90)), good = auto(grey((x) => x * 255));
  assert.ok(dark.exposure > 15 && dark.whites > 10, JSON.stringify(dark));
  assert.ok(Math.abs(good.exposure) < 8 && good.whites < 8 && good.blacks > -5, JSON.stringify(good));
  assert.deepEqual(auto(grey(() => 80)), {});
});

test("marks: an empty box is held at its line, a corner leaves the opposite one", () => {
  const box = { id: 1, kind: "box", m: [1, 0, 0, 1, 0, 0], pts: [[10, 10], [110, 60]], size: 4, color: "#ffffff" };
  assert.ok(hits(box, [10, 30], 3) && !hits(box, [60, 35], 3) && hits({ ...box, full: true }, [60, 35], 3));
  assert.ok(hits({ ...box, kind: "oval" }, [60, 10], 3) && !hits({ ...box, kind: "oval" }, [60, 35], 3));
  assert.ok(hits({ ...box, kind: "arrow" }, [60, 35], 3) && !hits({ ...box, kind: "arrow" }, [100, 20], 3));
  assert.deepEqual(pulled(box, 0, [0, 0]).pts, [[110, 60], [0, 0]]);
  assert.equal(nextStep([box, { ...box, kind: "step", text: "3" }]), "4");
});

test("the mount goes around the picture in the shape he asked for", () => {
  const m = { back: "white", pad: 10, round: 0, shade: 0, shape: "" };
  assert.deepEqual(mounted(1000, 500, m), { w: 1200, h: 700, x: 100, y: 100 });
  assert.deepEqual(mounted(1000, 500, { ...m, shape: "1:1" }), { w: 1200, h: 1200, x: 100, y: 350 });
  assert.deepEqual(mounted(1000, 500, { ...m, back: "none" }), { w: 1000, h: 500, x: 0, y: 0 });
  assert.ok(plain(NONE) && plain(with_({ look: "noir", much: 0 })) && !plain(with_({ mount: m })));
});
