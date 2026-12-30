// The wallpapers: which there are, what the sliders do to one, and how much of the page's colour lies over it so that words stay readable.
// No imports, so `npm test` runs it, and app.html has the same rule for the first paint.

/** In the order of the gallery. `flat`: no picture, the page draws it by itself. `lit`: it has a second layer of light in the palette's colour. */
export const WALLS = [
  { id: "tint", label: "Soft colour", flat: true },
  { id: "black-cliff", label: "Black cliff" }, { id: "broken-slab", label: "Broken slab" }, { id: "ember-cracks", label: "Ember cracks", lit: "hot" },
  { id: "scratched-panel", label: "Scratched panel" }, { id: "red-and-gold", label: "Red and gold" },
  { id: "carbon-weave", label: "Carbon weave" },
  { id: "grain", label: "Paper", flat: true }, { id: "plain", label: "Plain", flat: true }, { id: "own", label: "Your own" },
] as const satisfies readonly { id: string; label: string; flat?: true; lit?: "hot" }[];
export type Wall = { id: string; label: string; flat?: true; lit?: "hot" };
export const wallOf = (id: string): Wall => WALLS.find((w) => w.id === id) ?? WALLS.find((w) => w.id === "plain")!;
export const isFlat = (id: string) => !!wallOf(id).flat;
/** Their order in the strips small-d.jpg and small-l.jpg, 320 x 200 each. */
export const SMALL = WALLS.filter((w) => !("flat" in w) && w.id !== "own").map((w) => w.id as string);
/** Pictures that went with version 20: who has one of them gets the favourite. */
const GONE = ["dry-earth", "old-wall", "burnt-wood", "moon-ground", "reactor-core", "rain-window"];
/** settings.json `background`: the names of before stay, anything else is Plain. */
export const backgroundOf = (v: unknown): string => (v === "animals" ? "tint" : GONE.includes(v as string) ? "black-cliff" : WALLS.some((w) => w.id === v) ? (v as string) : "plain");

export const GLASSES = [["frosted", "Frosted"], ["liquid", "Liquid"]] as const;
export const glassOf = (v: unknown): string => (v === "liquid" ? "liquid" : "frosted");
const within = (v: unknown, min: number, max: number, rest: number) => (typeof v === "number" && Number.isFinite(v) ? Math.round(Math.min(max, Math.max(min, v))) : rest);
export const clearOf = (v: unknown) => within(v, 0, 100, 50);
/** The dark edges, a number for each look: a little in the dark, none in the light, where they make a bright picture look dirty.
    Once it was one number for both. One above 0 goes on in the dark. */
export type Edges = { dark: number; light: number };
export const edgesOf = (v: unknown): Edges => {
  const e = (typeof v === "number" ? { dark: v || undefined } : v ?? {}) as Partial<Edges>;
  return { dark: within(e.dark, 0, 100, 30), light: within(e.light, 0, 100, 0) };
};

/** What a wallpaper keeps for itself, the same in light and dark and with either glass. */
export type Tune = { bright: number; contrast: number; shine: number };
export const FRESH: Tune = { bright: 0, contrast: 0, shine: 100 };
export const tuneOf = (v: unknown): Tune => { const t = (v ?? {}) as Partial<Tune>; return { bright: within(t.bright, -20, 20, 0), contrast: within(t.contrast, -20, 20, 0), shine: within(t.shine, 0, 150, 100) }; };
export const tunesOf = (v: unknown): Record<string, Tune> => Object.fromEntries(Object.entries(v && typeof v === "object" ? v : {}).filter(([k]) => WALLS.some((w) => w.id === k)).map(([k, t]) => [k, tuneOf(t)]));

/** How much a colour of the picture is multiplied by, and what is added. `mid`: how bright the picture is, 0 to 1, so contrast turns around it. */
export function tone(t: Tune, mid: number): { slope: number; up: number } {
  const k = 1 + t.contrast / 50, b = 2 ** (t.bright / 50);
  return { slope: k * b, up: mid * (1 - k) * b };
}

const lin = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
export type Look = { /** rgb, 0 to 255, one after the other */ px: ArrayLike<number>; mid: number };
/** The veil of page colour over a picture, 0 to 1: as thin as the small words beside the cards allow. In the dark it goes by the brightest
    50th of the picture, in the light by the darkest 16th. */
export function veil(look: Look, dark: boolean, { slope, up }: { slope: number; up: number }): number {
  const base = dark ? [0.055, 0.047, 0.035] : [0.98, 0.955, 0.915], n = look.px.length / 3, L = new Float64Array(n);
  for (let v = dark ? 0.1 : 0.04; v < 0.9; v += 0.02) {
    for (let i = 0; i < n; i++) {
      const at = (c: number) => lin(Math.min(1, Math.max(0, (look.px[i * 3 + c] / 255) * slope + up)) * (1 - v) + base[c] * v);
      L[i] = 0.2126 * at(0) + 0.7152 * at(1) + 0.0722 * at(2);
    }
    L.sort();
    if (dark ? L[Math.floor(n * 0.98)] <= 0.046 : L[Math.floor(n * 0.06)] >= 0.3) return Math.round(v * 100) / 100;
  }
  return 0.9;
}
/** How dark the edges are drawn: the light look takes less of it. */
export const edgeOf = (edges: number, dark: boolean) => edges / (dark ? 125 : 220);
/** What is added to the share of card colour in the glass, in per cent, from the slider See through. */
export const clearAs = (clear: number) => `${((50 - clear) * 0.62).toFixed(2)}%`;
/** The tone as CSS filters, for the live picture and for the canvas alike. Which of the two comes first depends on the sign, so that neither
    cuts off what the other would bring back. "" when nothing changes. */
export function toneCss({ slope, up }: { slope: number; up: number }): string {
  if (Math.abs(slope - 1) < 1e-6 && Math.abs(up) < 1e-6) return "";
  const n = (v: number) => +v.toFixed(4), c = 1 - 2 * up, b = slope + 2 * up;
  return up <= 0 ? `brightness(${n(slope / c)}) contrast(${n(c)})` : `contrast(${n(slope / b)}) brightness(${n(b)})`;
}
