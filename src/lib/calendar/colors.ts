// One clear colour per calendar. The one in its file is kept unless it is too close to another calendar's.
// The user's pick (settings.json `calendar_colors`) wins. No Tauri imports, so node can test it.

export const SWATCHES = [
  ["#c2455a", "Rose"], ["#d9772b", "Orange"], ["#b8960f", "Mustard"], ["#4f9a3f", "Green"], ["#12968c", "Teal"],
  ["#2f7fc4", "Blue"], ["#6257d0", "Indigo"], ["#b04bb5", "Purple"], ["#8c6648", "Brown"], ["#6b7280", "Grey"],
] as const;

/** Hue in degrees, or null for a grey (or anything that is not #rrggbb). */
function hue(hex: string): number | null {
  const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex);
  if (!m) return null;
  const [r, g, b] = [m[1], m[2], m[3]].map((x) => parseInt(x, 16) / 255);
  const max = Math.max(r, g, b);
  const d = max - Math.min(r, g, b);
  if (d < 0.12) return null;
  const h = max === r ? (g - b) / d : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return (h * 60 + 360) % 360;
}

/** Degrees between two colours on the wheel; two greys are the same colour, a grey and a hue are far apart. */
export function apart(a: string, b: string): number {
  const [x, y] = [hue(a), hue(b)];
  if (x === null || y === null) return x === y ? 0 : 180;
  const d = Math.abs(x - y);
  return Math.min(d, 360 - d);
}

const NEAR = 35;

/** The colour for a new calendar: the one that is furthest from those in use, no brown or grey. */
export const freeColor = (used: string[]): string =>
  SWATCHES.slice(0, -2).map(([hex]) => ({ hex, far: Math.min(360, ...used.map((u) => apart(hex, u))) })).reduce((a, b) => (b.far > a.far ? b : a)).hex;

/** The calendars with the colour to draw each in, same order. The main calendar is placed first, the rest by id,
 *  so the answer does not depend on the order they come in. */
export function colored<C extends { id: string; color: string; primary: boolean }>(cals: C[], chosen: Record<string, string>): C[] {
  const out = new Map(cals.filter((c) => chosen[c.id]).map((c) => [c.id, chosen[c.id]]));
  const rest = cals.filter((c) => !out.has(c.id)).sort((a, b) => Number(b.primary) - Number(a.primary) || (a.id < b.id ? -1 : 1));
  for (const c of rest) {
    const taken = [...out.values()];
    const room = (x: string) => Math.min(180, ...taken.map((t) => apart(x, t)));
    let pick = c.color;
    // Grey and Brown are left for the user to choose; they look switched off.
    if (room(pick) < NEAR) pick = SWATCHES.slice(0, 8).map(([x]) => x as string).reduce((best, x) => (room(x) > room(best) ? x : best));
    out.set(c.id, pick);
  }
  return cals.map((c) => ({ ...c, color: out.get(c.id)! }));
}
