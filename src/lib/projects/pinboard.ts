// The pin board: how large each piece is, where it hangs when it has no place yet, how it is turned and how its paper is torn.
// All of it comes from the piece's own words or file name, so a piece never changes by itself. A board is 1200 units wide (600 on a phone).
// No Tauri or $lib imports, so `npm test` runs it.

export type Place = { x: number; y: number; what: string };
export type Box = { w: number; h: number };
export const WIDE = 1200, NARROW = 600, EDGE = 34, FOOT = 46;
const LAP = 13; // so far a piece may lie over its neighbour
const STEP = 10;

/** A number from words, always the same one. */
export function seed(text: string): number {
  let h = 2166136261;
  for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 16777619);
  h = Math.imul(h ^ (h >>> 15), 2246822507);
  return (h ^ (h >>> 13)) >>> 0;
}
/** Chance that is no chance: the same row of numbers from 0 to 1 for the same seed. */
export function chance(s: number) {
  let a = s;
  return () => { a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
}

/** A small turn, never none. */
export const turnOf = (what: string, most = 2.8) => { const n = seed(`turn ${what}`), v = 0.7 + ((n >>> 3) % 1000) / 1000 * (most - 0.7); return Math.round((n & 1 ? v : -v) * 10) / 10; };
export const pick = (what: string, of: string, n: number) => seed(`${of} ${what}`) % n;

/** How many letters wide a word is: an emoji takes the room of three, a Chinese or Japanese sign almost of two. */
const wideOf = (w: string) => [...new Intl.Segmenter().segment(w)].reduce((n, { segment: s }) => n + (/\p{Extended_Pictographic}|\p{Regional_Indicator}/u.test(s) ? 3 : /[\u2e80-\u9fff\uac00-\ud7af\uff00-\uff60]/.test(s) ? 1.8 : 1), 0);

/** Lines that `text` needs in a width of so many letters. A word that is too long breaks. */
export function lines(text: string, letters: number): number {
  let n = 1, at = 0;
  for (const w of text.split(/\s+/)) {
    let l = wideOf(w);
    if (at && at + 1 + l > letters) { n++; at = 0; } else if (at) at++;
    while (l > letters) { n++; l -= letters; }
    at += l;
  }
  return n;
}

/** Words on paper: few are written large, many small. `size` is the letter, in units. */
export function noteBox(text: string): Box & { size: number } {
  const n = wideOf(text), size = n <= 16 ? 36 : n <= 44 ? 28 : n <= 140 ? 24 : 20, letter = size * 0.6;
  const word = Math.max(...text.split(/\s+/).map(wideOf));
  const wide = n <= 16 ? n * letter * 1.08 + 30 : Math.max(Math.sqrt(n * letter * size * 1.2 * 2.1), Math.min(word, 16) * letter + 8);
  const w = Math.round(Math.min(430, Math.max(120, wide)) + 60);
  return { size, w, h: Math.round(lines(text, Math.floor((w - 60) / letter)) * size * 1.18 + 58) };
}

/** A photo in its own shape: all have about the same amount of paper, some a little more. `ratio` is width over height, `much` the paper there is for it. */
export function printBox(ratio: number, what: string, caption: boolean, much = 1): Box & { pic: number } {
  const r = Math.min(2.4, Math.max(0.5, ratio)), area = (60_000 + pick(what, "size", 5) * 9_000) * much;
  const w = Math.round(Math.min(400, Math.sqrt(area * r))), pic = Math.round(w / r);
  return { w: w + 22, h: pic + 22 + (caption ? 42 : 10), pic };
}

/** Where each piece hangs: at its own saved place, else at the free one nearest to the top and the middle. Pieces that come later
    move none of those before them. */
export function arrange(pieces: (Box & { what: string })[], saved: Place[], wide = WIDE): { x: number; y: number; z: number }[] {
  const lap = wide < WIDE ? 0 : LAP; // on a phone nothing may cover the x of its neighbour
  const own = new Map<string, { at: Place; z: number }[]>();
  saved.forEach((at, z) => own.set(at.what, [...(own.get(at.what) ?? []), { at, z }]));
  const out: ({ x: number; y: number; z: number } | null)[] = pieces.map((p) => {
    const s = own.get(p.what)?.shift();
    return s ? { x: Math.max(-20, Math.min(wide - p.w + 20, s.at.x)), y: Math.max(0, s.at.y), z: s.z } : null;
  });
  const lie: (Box & { x: number; y: number })[] = pieces.flatMap((p, i) => (out[i] ? [{ ...out[i]!, w: p.w, h: p.h }] : []));
  pieces.forEach((p, i) => {
    if (out[i]) return;
    const deep = Math.max(EDGE, ...lie.map((q) => q.y + q.h - lap)), right = Math.max(EDGE, wide - EDGE - p.w);
    let best = { x: EDGE, y: deep }, cost = Infinity;
    for (let y = EDGE; y <= deep; y += STEP) {
      if (y > cost) break;
      const beside = lie.filter((q) => Math.min(y + p.h, q.y + q.h) - Math.max(y, q.y) > lap);
      for (let x = EDGE; x <= right; x += STEP) {
        const c = y + Math.abs(x + p.w / 2 - wide / 2) * 0.24;
        if (c >= cost || beside.some((q) => Math.min(x + p.w, q.x + q.w) - Math.max(x, q.x) > lap)) continue;
        cost = c;
        best = { x, y };
      }
    }
    out[i] = { ...best, z: saved.length + i };
    lie.push({ ...best, w: p.w, h: p.h });
  });
  return out as { x: number; y: number; z: number }[];
}

/** The board ends a little under its lowest piece. */
export const depth = (pieces: Box[], at: { y: number }[]) => Math.max(0, ...pieces.map((p, i) => at[i].y + p.h)) + FOOT;

/** The places to keep, the piece in front last. Two pieces with the same words have their lines in the order of the pieces, as `arrange` gives them out. */
export function kept(pieces: { what: string }[], at: { x: number; y: number; z: number }[]): Place[] {
  const own = new Map<string, Place[]>();
  pieces.forEach(({ what }, i) => own.set(what, [...(own.get(what) ?? []), { x: Math.round(at[i].x), y: Math.round(at[i].y), what }]));
  return pieces.map((p, i) => ({ what: p.what, z: at[i].z })).sort((a, b) => a.z - b.z).map(({ what }) => own.get(what)!.shift()!);
}

/** The edge of a piece of paper that was torn out, as a path: `deep` units of teeth, inside a box of w by h. */
export function torn(w: number, h: number, what: string, deep = 5): string {
  const r = chance(seed(`torn ${deep} ${what}`)), p: [number, number][] = [];
  const side = (n: number, at: (t: number, d: number) => [number, number]) => {
    let slow = r(); // a tear runs in long waves with small teeth on them
    for (let i = 0; i < n; i++) { if (i % 4 === 0) slow = r(); p.push(at((i + 0.15 + r() * 0.7) / n, deep * (0.25 + slow * 0.45 + r() * 0.3))); }
  };
  const nx = Math.max(6, Math.round(w / 15)), ny = Math.max(5, Math.round(h / 15));
  side(nx, (t, d) => [t * w, d]);
  side(ny, (t, d) => [w - d, t * h]);
  side(nx, (t, d) => [w - t * w, h - d]);
  side(ny, (t, d) => [d, h - t * h]);
  return `M${p.map(([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`).join("L")}Z`;
}
