import test from "node:test";
import assert from "node:assert/strict";
import { oklch, pair, vars } from "../src/lib/media/tint-logic.ts";

const px = (...runs) => runs.flatMap(([n, r, g, b, a = 255]) => Array.from({ length: n }, () => [r, g, b, a]).flat());

test("oklch matches the CSS values", () => {
  const near = (a, b, e) => assert.ok(Math.abs(a - b) < e, `${a} is not ${b}`);
  const red = oklch(255, 0, 0);
  near(red.l, 0.628, 0.002); near(red.c, 0.2577, 0.002); near(red.h, 29.2, 0.3);
  near(oklch(255, 255, 255).c, 0, 0.001);
});

test("pair finds the main colour and a second one away from it", () => {
  const [a, b] = pair(px([700, 30, 90, 160], [200, 220, 120, 40], [400, 10, 10, 10]));
  assert.ok(a.h > 235 && a.h < 270, `blue, not ${a.h}`);
  assert.ok(b.h > 45 && b.h < 80, `orange, not ${b.h}`);
  const [c, d] = pair(px([500, 180, 40, 40]));
  assert.equal(c.h, d.h); // one colour stands for both
});

test("a grey, black or empty cover gives no tint", () => {
  assert.equal(pair(px([500, 128, 128, 128], [500, 20, 20, 20])), undefined);
  assert.equal(pair(px([990, 90, 90, 92], [5, 255, 0, 0])), undefined); // a small red mark is not the cover's colour
  assert.equal(pair(px([500, 255, 0, 0, 0])), undefined);
  assert.equal(vars(undefined), "");
});

// ---- Text on a tinted page, with the same numbers as app.css ----
const rgb = ([l, c, h]) => { // oklch to linear sRGB, cut to what a screen shows
  const a = c * Math.cos((h * Math.PI) / 180), b = c * Math.sin((h * Math.PI) / 180);
  const [L, M, S] = [l + 0.3963377774 * a + 0.2158037573 * b, l - 0.1055613458 * a - 0.0638541728 * b, l - 0.0894841775 * a - 1.291485548 * b].map((x) => x ** 3);
  return [4.0767416621 * L - 3.3077115913 * M + 0.2309699292 * S, -1.2684380046 * L + 2.6097574011 * M - 0.3413193965 * S, -0.0041960863 * L - 0.7034186147 * M + 1.707614701 * S].map((x) => Math.min(1, Math.max(0, x)));
};
const lum = (k) => { const [r, g, b] = rgb(k); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((m, n) => n - m); return (x + 0.05) / (y + 0.05); };

test("text keeps 4.5:1 on a tinted page and on the banner, light and dark, for every hue", () => {
  const worst = { r: 99 };
  for (let h = 0; h < 360; h += 10) for (const c of [0.02, 0.09, 0.3]) for (const l of [0.1, 0.5, 0.95]) {
    const css = vars([{ l, c, h }, { l, c, h: (h + 120) % 360 }]);
    const [p, g] = [...css.matchAll(/oklch\(([\d.]+) ([\d.]+) ([\d.]+)\)/g)].map((m) => m.slice(1).map(Number)), nc = Number(/--nc:([\d.]+)/.exec(css)[1]), nh = p[2];
    const say = (what, a, b) => { const r = ratio(a, b); if (r < worst.r) Object.assign(worst, { r, what, h, c, l }); };
    const from = (k, L, max) => [L, Math.min(k[1], max), k[2]];
    const light = [from(p, 0.9, 0.045), from(g, 0.925, 0.045), [0.965, nc, nh], [0.993, nc * 0.5, nh]];
    const dark = [from(p, 0.29, 0.08), from(g, 0.26, 0.07), [0.16, nc * 0.8, nh], [0.21, nc, nh]];
    for (const bg of light) for (const [n, t] of [["ink-soft", from(p, 0.47, 0.03)], ["accent", [Math.min(p[0], 0.5), p[1], p[2]]], ["gold", [Math.min(g[0], 0.52), g[1], g[2]]]]) say(`light ${n}`, t, bg);
    for (const bg of dark) for (const [n, t] of [["ink-soft", from(p, 0.75, 0.025)], ["accent", from(p, 0.8, 0.11)], ["gold", from(g, 0.8, 0.1)]]) say(`dark ${n}`, t, bg);
    for (const bg of [from(p, 0.27, 0.085), from(g, 0.44, 0.11)]) say("banner", [1, 0, 0], bg);
  }
  assert.ok(worst.r >= 4.5, JSON.stringify(worst));
});
