// The look as a whole: what one place in app.css decides, and no page writes again.
import { test } from "node:test";
import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import { oklch } from "../src/lib/media/tint-logic.ts";

const css = readFileSync("src/app.css", "utf8");
const files = globSync("src/**/*.svelte").map((f) => [f.replaceAll("\\", "/"), readFileSync(f, "utf8")]);

const rgb = ([l, c, h]) => { // oklch to linear sRGB, cut to what a screen shows
  const a = c * Math.cos((h * Math.PI) / 180), b = c * Math.sin((h * Math.PI) / 180);
  const [L, M, S] = [l + 0.3963377774 * a + 0.2158037573 * b, l - 0.1055613458 * a - 0.0638541728 * b, l - 0.0894841775 * a - 1.291485548 * b].map((x) => x ** 3);
  return [4.0767416621 * L - 3.3077115913 * M + 0.2309699292 * S, -1.2684380046 * L + 2.6097574011 * M - 0.3413193965 * S, -0.0041960863 * L - 0.7034186147 * M + 1.707614701 * S].map((x) => Math.min(1, Math.max(0, x)));
};
const lum = (c) => { const [r, g, b] = rgb(c); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };

test("a large card in the dark is deep in every palette, and white words read on it", () => {
  const dark = css.match(/\[data-scheme="dark"\] \{[\s\S]*?\n\}/)[0];
  const of = (name) => dark.match(new RegExp(`--${name}: oklch\\(from var\\(--p\\) ([\\d.]+) min\\(c, ([\\d.]+)\\) h\\)`)).slice(1).map(Number);
  const ink = dark.match(/--fill-ink: oklch\(([\d.]+) ([\d.]+) ([\d.]+)\)/).slice(1).map(Number);
  const palettes = [...css.matchAll(/^\[data-palette="(\w+)"\]\s*\{ --p: #(\w{6})/gm)];
  assert.equal(palettes.length, 15);
  for (const [, id, hex] of palettes) {
    const { c, h } = oklch(...[0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16)));
    for (const name of ["fill", "fill-2"]) {
      const [l, most] = of(name), ground = [l, Math.min(c, most), h];
      assert.ok(lum(ground) < 0.06, `${id}: --${name} is bright at night, ${lum(ground).toFixed(3)}`);
      assert.ok(ratio(ink, ground) > 9, `${id}: words on --${name} have ${ratio(ink, ground).toFixed(1)} to 1`);
    }
  }
});

test("only app.css draws a large filled card", () => {
  const own = files.flatMap(([f, t]) => [...t.matchAll(/^\s*([^{}\n]*)\{[^}]*linear-gradient\(150deg, var\(--accent\), var\(--accent-deep\)\)/gm)].map((m) => `${f} ${m[1].trim()}`));
  assert.deepEqual(own.sort(), ["src/lib/ui/PageTabs.svelte .pill", "src/routes/+layout.svelte .pill"]);
});

test("a page with a strip of its own ends at its foot, as far as the column goes, and the strip stays whole", async () => {
  const { maskWith } = await import("../src/lib/shell/split-logic.ts");
  const [hole, under, beside] = maskWith({ x: 32, y: 130, w: 700, h: 52, round: 24, to: 752 }).split(/no-repeat,?/).map((s) => s.trim());
  assert.match(hole, /rx='24'.*\) 32px 130px \/ 700px 52px$/);
  assert.match(under, /calc\(1 - var\(--veil\)\)\) 182px, #000 calc\(182px \+ 14px\)\) 0 0 \/ 752px 100%$/);
  assert.match(beside, /var\(--veil\)\)\) var\(--foot\).* 752px 0 \/ 100% 100%$/);
  const h = (x) => ({ x, y: 58, w: 90, h: 40, round: 20 }), two = maskWith({ ...h(0), w: 900, to: 920, holes: [h(600), h(700)] }); // the title beside them goes
  assert.equal(two.match(/url\(/g).length, 2);
  assert.match(two, /700px 58px \/ 90px 40px no-repeat, linear-gradient\(rgb\(0 0 0 \/ calc\(1 - var\(--veil\)\)\) 98px/);
});

test("a large picture stays behind the tabs until its foot comes by, and they close without a jump", async () => {
  const { veilAt } = await import("../src/lib/shell/split-logic.ts"), all = Array.from({ length: 80 }, (_, i) => veilAt(400 - i * 5));
  assert.equal(veilAt(400), 0);
  assert.equal(veilAt(14), 1); // the first row stands at the foot of the tabs
  assert.ok(all.every((v, i) => !i || (v >= all[i - 1] && v - all[i - 1] < 0.05)));
});

test("a paper picture has the colour that the name of the piece says, and plain paper when it says none", async () => {
  const { clothes, dish } = await import("../src/lib/art/names.ts"), art = readFileSync("src/lib/art/art.css", "utf8");
  const said = ["Cream knit", "White sneakers", "Off-white tee", "Dark green parka", "light blue jeans", "Navy and white striped shirt", "Wine red dress", "Khaki shorts", "Striped shirt", "Wool coat", "Goldie boots", "Infrared cap"].map((n) => clothes(n).slice(5));
  assert.deepEqual(said, ["c-cream", "c-white", "c-cream", "c-green darker", "c-blue lighter", "c-navy t-white striped", "c-burgundy", "c-olive", "plain striped", "plain", "plain", "plain"]);
  for (const c of new Set(said.join(" ").match(/\b[ct]-[a-z]+/g))) assert.ok(art.includes(`.art.${c} {`), c + " has no colour");
  assert.deepEqual(["Pancakes", "Lemon chicken traybake", "Veggie chilli", "Pasta salad", "Chicken noodle soup", "Pho", "Baked beans", "Gran's Sunday thing"].map(dish), ["recipe-pan", "recipe-tray", "recipe", "recipe-bowl", "recipe", "recipe-bowl", "recipe-tray", "recipe"]);
  const { wearKind } = await import("../src/lib/home/home-logic.ts");
  for (const n of ["Cream knit", "Striped shirt", "White tee", "White sneakers", "Black boots", "Silk scarf"]) assert.ok(globSync(`src/lib/art/covers/wear-${wearKind(n)}.svg`).length, n);
  assert.equal(new Set(["Cream knit", "Striped shirt", "White tee", "White sneakers", "Black boots"].map((n) => wearKind(n))).size, 5);
});
