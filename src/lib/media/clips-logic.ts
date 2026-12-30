// Pure helpers for the Clips page: what a black picture is, where the black bars in a video are, which clip gets a picture next,
// and the folders of games.
// No Tauri or $lib imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { clipDate } from "./lib-logic.ts";
// @ts-ignore the same
import { misfit } from "./cover-logic.ts";

// ---- Black pictures ----

/** Brighter than this, of 255, can be seen. Black in a video is 0, or 16 when its range is read wrong, and a JPEG adds a little. */
const SEEN = 18;
const bright = (px: ArrayLike<number>, i: number) => px[i] * 0.2126 + px[i + 1] * 0.7152 + px[i + 2] * 0.0722;
/** The share of a picture (its RGBA bytes) that can be seen. */
export function lit(px: ArrayLike<number>) {
  let n = 0;
  for (let i = 0; i < px.length; i += 4) if (bright(px, i) > SEEN) n++;
  return px.length ? n / (px.length / 4) : 0;
}
/** Under this share a frame counts as black and a later one is tried: the 98% of ffmpeg's own blackframe rule. A night scene has far more. */
export const DARK = 0.02;
/** Under this share there is no picture at all. Between the two, a lamp in the dark is still better than none. */
export const BLACK = 0.002;

/** The seconds to look at, first to last: 1 s as it always was, a little later, then across the clip. Six at most. */
export function moments(length: number): number[] {
  const d = length > 0 && Number.isFinite(length) ? length : 2;
  const first = Math.min(1, d / 2), out = [first];
  for (const t of [3, 8, d * 0.3, d * 0.55, d * 0.8].sort((a, b) => a - b)) if (t > out.at(-1)! + 0.5 && t < d - 0.1) out.push(t);
  return out;
}

// ---- Black bars inside the video ----

/** How bright each pixel is, from the RGBA bytes. With `was`, the brighter of the two: over a few moments only a bar stays black. */
export function glow(px: ArrayLike<number>, was?: Uint8Array): Uint8Array {
  const out = was ?? new Uint8Array(px.length / 4);
  for (let i = 0; i < out.length; i++) out[i] = Math.max(out[i], bright(px, i * 4));
  return out;
}

/** Further than this from the black of its bar, a pixel is no bar. */
const EVEN = 4;
/** The share of a line that may be something else and the line is still bar: a clock or a logo in it. */
const TEXT = 0.15;
/** The picture starts with a line that has more than this. A torch or a moon in the dark grows line by line, a bar ends at once. */
const EDGE = 0.4;
/** The bars at both ends of `n` lines of `m` pixels together, `at` gives a pixel. No bars: undefined. */
function ends(n: number, m: number, at: (line: number, i: number) => number): [number, number] | undefined {
  const side = (line: (k: number) => number) => {
    const black = Array.from({ length: m }, (_, i) => at(line(0), i)).sort((a, b) => a - b)[m >> 1];
    if (black > SEEN) return;
    const mean = (k: number) => { let c = 0; for (let i = 0; i < m; i++) c += at(line(k), i); return c / m; };
    const other = (k: number) => { let c = 0; for (let i = 0; i < m; i++) if (Math.abs(at(line(k), i) - black) > EVEN) c++; return c / m; };
    let bar = 0;
    while (bar <= n / 3 && other(bar) <= TEXT) bar++;
    if (bar < 2 || bar > n / 3) return;
    let from = bar;
    while (other(from) <= EDGE) if (++from > bar + 3) return;
    for (const last = from + 3; from < last && mean(from) < mean(from + 1) * 0.75; ) from++; // a small video has a soft edge
    return from;
  };
  const a = side((k) => k), b = a && side((k) => n - 1 - k);
  if (a && b && a + b <= n / 3 && Math.abs(a - b) <= Math.max(2, Math.max(a, b) * 0.15)) return [a, b];
}

export type Box = { x: number; y: number; w: number; h: number };
/** The picture inside the black bars, from what `glow` made of a few moments, `w` wide. The bars at two sides must be about the
    same, and a third at most together. No bars: undefined. */
export function unbar(light: Uint8Array, w: number): Box | undefined {
  const h = light.length / w, x = ends(w, h, (c, i) => light[i * w + c]) ?? [0, 0], wide = w - x[0] - x[1];
  const y = ends(h, wide, (r, i) => light[r * w + x[0] + i]) ?? [0, 0];
  if (x[0] || y[0]) return { x: x[0], y: y[0], w: wide, h: h - y[0] - y[1] };
}
/** Two sides across from each other are dark, so there may be bars: other moments, or the video itself, have to say. */
export function maybeBars(light: Uint8Array, w: number): boolean {
  const h = light.length / w, dark = (from: number, step: number, n: number) => { let c = 0; for (let i = 0; i < n; i++) if (light[from + i * step] > SEEN + 14) c++; return c <= n * TEXT; };
  return (dark(0, w, h) && dark(w - 1, w, h)) || (dark(0, 1, w) && dark((h - 1) * w, 1, w));
}
/** The part of `b` that fills the shape of the whole picture, from its middle: without bars at the sides, a little of the top and the bottom goes. */
export function fill(b: Box, w: number, h: number): Box {
  const cw = Math.min(b.w, (b.h * w) / h), ch = (cw * h) / w;
  return { x: b.x + (b.w - cw) / 2, y: b.y + (b.h - ch) / 2, w: cw, h: ch };
}

type Pic = { key: string; thumb: string; cloud: boolean; small?: boolean };
/** What to do next, tiles on screen first: `make` a picture for a clip that has none, or `check` a few that were made before
    the rules for black. `looked` holds the keys that went through them, 1 for black at every moment, `skip` the ones tried in
    this window. A picture that is gone is made again: a clip can come back from the bin without it. An old small picture gets
    `sharper` after the others of its place, on screen or off it; `sharp` holds the ones that did. */
export const nextLook = <T extends Pic>(list: T[], skip: Set<string>, visible: Keys, looked: Record<string, unknown>, many = 6, sharp?: Set<string>) => looks(list, skip, visible, looked, many)(sharp);
type Keys = Pick<Set<string>, "has" | "keys">;
type Look<T> = { make?: T; sharper?: T; check: T[] };
/** The same, asked again and again while the work goes on. What is on screen is found by its key, and each search in the rest goes on where the last
    one stopped, as what is done never comes back: with 50,000 clips each answer took half a second from the top. */
export function looks<T extends Pic>(list: T[], skip: Set<string>, visible: Keys, looked: Record<string, unknown>, many = 6): (sharp?: Set<string>) => Look<T> {
  let place: Map<string, number> | undefined;
  const from = { make: 0, check: 0, small: 0 };
  const make = (c: T) => !c.thumb && !c.cloud && !skip.has(c.key) && looked[c.key] !== 1, check = (c: T) => !!c.thumb && !skip.has(c.key) && !(c.key in looked);
  /** The first ones that `ok` takes, and the place of the first of them for the next time. */
  const rest = (what: keyof typeof from, ok: (c: T) => boolean, n: number) => {
    const l: T[] = [];
    let i = from[what], first = -1;
    for (; i < list.length && l.length < n; i++) if (ok(list[i])) { l.push(list[i]); if (first < 0) first = i; }
    from[what] = first < 0 ? i : first;
    return l;
  };
  return (sharp) => {
    place ??= new Map(list.map((c, i) => [c.key, i]));
    const near = [...visible.keys()].flatMap((k) => place!.get(k) ?? []).sort((a, b) => a - b).map((i) => list[i]);
    const small = (c: T) => !!sharp && !!c.small && !!c.thumb && !c.cloud && looked[c.key] !== 1 && !sharp.has(c.key);
    const now = near.find(make);
    if (now) return { make: now, check: [] };
    const old = near.filter(check).slice(0, many);
    if (old.length) return { check: old };
    const soon = near.find(small);
    if (soon) return { sharper: soon, check: [] };
    const [later] = rest("make", make, 1);
    if (later) return { make: later, check: [] };
    const more = rest("check", check, many);
    return more.length || !sharp ? { check: more } : { sharper: rest("small", small, 1)[0], check: [] };
  };
}

// ---- The folders ----

/** What was made while no game ran. It stands right after All clips, also when it is empty. */
export const DESKTOP = "Desktop";
/** Loose files with no game in their name. */
export const LOOSE = "Other";
/** A game with this many files, or fewer, has a small folder at the end. */
export const FEW = 3;

/** The folder a file belongs to. An old folder of screen recordings was the desktop too; its files stay where they are. */
export const groupOf = (game: string) => (/^screen recordings?$/i.test(game) ? DESKTOP : game);

export type Group<T> = { game: string; items: T[] };
/** One group for each game, its newest file first: the game with the most files first, the loose files last. Desktop stands apart. */
export function groups<T extends { game: string; name: string; mtime: number }>(list: T[]): { desktop: Group<T>; games: Group<T>[] } {
  const m = new Map<string, { at: number; c: T }[]>([[DESKTOP, []]]);
  for (const c of list) {
    const g = groupOf(c.game), one = { at: clipDate(c), c };
    m.get(g)?.push(one) ?? m.set(g, [one]);
  }
  const all = [...m].map(([game, l]) => ({ game, items: l.sort((a, b) => b.at - a.at).map((x) => x.c) }));
  const last = (g: Group<T>) => +(g.game === LOOSE);
  return { desktop: all[0], games: all.slice(1).sort((a, b) => last(a) - last(b) || b.items.length - a.items.length || a.game.localeCompare(b.game)) };
}
type Counted = { game: string; n: number };
/** The large folders, and the small ones at the end: games with a few files, and the loose files. A short end is not worth a size of its own. */
export function shelves<T extends Counted>(games: T[]): { large: T[]; small: T[] } {
  const cut = games.findIndex((g) => g.game === LOOSE || g.n <= FEW);
  return cut < 4 || games.length - cut < 4 ? { large: games, small: [] } : { large: games.slice(0, cut), small: games.slice(cut) };
}
/** The games on All clips, the ones with the most files first: those with a poster, side by side, as many as fit. With no poster at
    all they show what they have. Loose files are no game. */
export function onAll<T extends Counted>(games: T[], poster: (game: string) => string | undefined): T[] {
  const all = games.filter((g) => g.game !== LOOSE), tall = all.filter((g) => poster(g.game));
  return (tall.length ? tall : all).slice(0, 8); // the box has room for five
}

export type GameArt = { wide: string; poster: string };
export type Picture = { src: string; /** a frame of a clip, no art */ frame: boolean };
/** The pictures a folder can show, the best first: wide art, the poster, then a frame of a clip. With none of them it is a drawn tile.
    In a box that stands (`stand`) the poster comes first. */
export function pictures({ wide, poster }: GameArt, frame: string, stand = false): Picture[] {
  const art = [{ src: wide, frame: false }, { src: poster, frame: false }];
  return [...(stand ? art.reverse() : art), { src: frame, frame: true }].filter((p) => p.src);
}
/** Art whose shape is not the one of its box shows whole, on the ground. Only a thin edge is ever cut: 616 x 353 fills 16:9, a header
    of 460 x 215 does not. */
export const isWhole = (w: number, h: number, stand = false) => misfit(w, h, !stand) > 0.1;

const flat = (s: string) => s.toLowerCase().normalize("NFD").replace(/[^\p{L}\p{N}]/gu, "");
/** The games whose name has what was typed, without looking at accents, spaces and dots: `repo` finds R.E.P.O. */
export const named = <T extends { game: string }>(games: T[], q: string) => (flat(q) ? games.filter((g) => flat(g.game).includes(flat(q))) : games);

// ---- The search over Photos and Screenshots ----

/** The words of a text as the search reads them, without accents and dots. */
export const wordsOf = (s: string) => s.split(/\s+/).map(flat).filter(Boolean).join(" ");
/** The files that have every word typed. `says` holds the words of each one (`wordsOf`), in the same order. */
export function finds<T>(list: T[], says: string[], q: string): T[] {
  const typed = wordsOf(q).split(" ");
  return typed[0] ? list.filter((_, i) => typed.every((w) => says[i].includes(w))) : list;
}

// ---- A file by its path ----

const plain = (p: string) => p.replace(/\\/g, "/").replace(/^\/\/\?\//, "").toLowerCase();
/** The same file, whichever way its slashes and letters are written. */
export const sameFile = (a: string, b: string) => plain(a) === plain(b);
/** Which of the two views a file is in. */
export const kindOf = (path: string): "clips" | "shots" => (/\.(png|jpe?g|webp|bmp|gif|jxr)$/i.test(path) ? "shots" : "clips");
