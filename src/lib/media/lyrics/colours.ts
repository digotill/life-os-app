// The colours of the stage, made from the two of the cover, or of the palette when there is none. No DOM, so `npm test` runs it.
import type { Colour } from "../tint-logic";

export type Lab = [number, number, number];
/** `base`: the dark. `light`: what shines behind the words, at its strongest. `ink`: the words. `lit`: the key word, and one that comes. */
export type Look = { base: Lab; light: Lab; ink: Lab; lit: Lab };

const lab = (l: number, c: number, h: number): Lab => [l, c * Math.cos((h * Math.PI) / 180), c * Math.sin((h * Math.PI) / 180)];
export function rgb([l, a, b]: Lab): Lab {
  const x = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3, y = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3, z = (l - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return [4.0767416621 * x - 3.3077115913 * y + 0.2309699292 * z, -1.2684380046 * x + 2.6097574011 * y - 0.3413193965 * z, -0.0041960863 * x - 0.7034186147 * y + 1.707614701 * z]
    .map((v) => { v = Math.min(1, Math.max(0, v)); return v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055; }) as Lab;
}

/** Two lights for one song: the lines go from one to the other, and what comes back has the second one. */
export function looks([p, g]: readonly [Colour, Colour]): [Look, Look] {
  const way = ((g.h - p.h + 540) % 360) - 180, h2 = Math.abs(way) < 25 ? p.h + 48 : g.h;
  // A dark yellow is mud: deep down it goes to amber.
  const warm = (h: number) => { h = ((h % 360) + 360) % 360; return h > 62 && h < 118 ? h - (h - 56) * 0.5 : h; };
  return ([[p.c, warm(p.h)], [g.c, warm(h2)]] as const).map(([c, h]): Look => ({
    base: lab(0.115, 0.022, h), light: lab(0.47, Math.min(0.13, Math.max(0.055, c * 0.85)), h), ink: lab(0.975, 0.012, h), lit: lab(0.81, Math.min(0.17, Math.max(0.09, c * 1.15)), h),
  })) as [Look, Look];
}
