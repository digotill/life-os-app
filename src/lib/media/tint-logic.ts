// Pure colour work for pages tinted by their cover. No DOM and no $lib imports, so `npm test` runs it.

/** A colour in oklch: lightness 0 to 1, chroma, hue in degrees. */
export type Colour = { l: number; c: number; h: number };
const clamp = (n: number, a: number, b: number) => Math.min(b, Math.max(a, n));

export function oklch(r: number, g: number, b: number): Colour {
  const [R, G, B] = [r, g, b].map((n) => ((n /= 255) <= 0.04045 ? n / 12.92 : ((n + 0.055) / 1.055) ** 2.4));
  const l = Math.cbrt(0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B);
  const m = Math.cbrt(0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B);
  const s = Math.cbrt(0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B);
  const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, Z = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return { l: 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, c: Math.hypot(A, Z), h: ((Math.atan2(Z, A) * 180) / Math.PI + 360) % 360 };
}

/** The two colours that say most about a picture (RGBA bytes): the strongest hue, then the strongest one clearly away from it.
    A picture with almost no colour gives undefined. */
export function pair(px: ArrayLike<number>): [Colour, Colour] | undefined {
  const bins = Array.from({ length: 24 }, () => ({ w: 0, l: 0, c: 0, x: 0, y: 0 }));
  let all = 0;
  for (let i = 0; i + 3 < px.length; i += 4) {
    if (px[i + 3] < 128) continue;
    all++;
    const p = oklch(px[i], px[i + 1], px[i + 2]);
    if (p.c < 0.035 || p.l < 0.14 || p.l > 0.96) continue; // black, white and grey say nothing
    const b = bins[Math.floor(p.h / 15) % 24], a = (p.h * Math.PI) / 180;
    b.w += p.c; b.l += p.l * p.c; b.c += p.c * p.c; b.x += Math.cos(a) * p.c; b.y += Math.sin(a) * p.c;
  }
  if (!all || bins.reduce((n, b) => n + b.w, 0) / all < 0.012) return;
  // a hue on the edge of two bins counts with its neighbours
  const near = (i: number) => bins[i].w + (bins[(i + 23) % 24].w + bins[(i + 1) % 24].w) / 2;
  const best = (ok: (i: number) => boolean) => bins.reduce((m, b, i) => (b.w && ok(i) && (m < 0 || near(i) > near(m)) ? i : m), -1);
  const mean = (i: number): Colour => { const b = bins[i]; return { l: b.l / b.w, c: b.c / b.w, h: ((Math.atan2(b.y, b.x) * 180) / Math.PI + 360) % 360 }; };
  const one = best(() => true);
  const two = best((i) => { const d = Math.abs(i - one); return Math.min(d, 24 - d) >= 3 && near(i) > near(one) * 0.12; });
  return [mean(one), mean(two < 0 ? one : two)];
}

/** The two colours as the palette variables of app.css (--p, --g, --nh, --nc), held where text on them and in them keeps 4.5:1, light and dark.
    "" for a grey cover. */
export function vars(two: [Colour, Colour] | undefined): string {
  if (!two) return "";
  const [p, g] = two, n = (x: number, d = 3) => +x.toFixed(d);
  const col = (k: Colour, a: number, b: number) => `oklch(${n(clamp(k.l, a, b))} ${n(clamp(k.c, 0.05, 0.13))} ${n(k.h, 1)})`;
  return `--p:${col(p, 0.36, 0.45)};--g:${col(g, 0.4, 0.46)};--nh:${n(p.h, 1)};--nc:${n(clamp(p.c * 0.3, 0.015, 0.026))}`;
}
