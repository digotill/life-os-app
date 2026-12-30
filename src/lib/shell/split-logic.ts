// The numbers and rules of two pages side by side (split.svelte.ts). No screen in here, so tests/split.test.mjs can ask it.

/** The line between the two pages, and the room beside it. */
export const GAP = 10;
/** The left page takes 35 to 65% of the room. */
export const FROM = 0.35, TO = 0.65;
/** The smallest width of a half in the window. */
export const LEAST = 400;
/** So close to the middle, in parts of the room, the line is held a little, and goes there when it is let go. */
const HOLD = 0.022;
/** So far past its last place, in parts of the room, the line closes a page when it is let go. */
const PAST = 0.1;

/** Two pages have room. */
export const fits = (room: number) => room >= 2 * LEAST + GAP;

/** How far the line may go in this room, as parts of it: in a small window less than 35 to 65%. */
export function limits(room: number): [number, number] {
  const least = room > 0 ? (LEAST + GAP / 2) / room : 0.5;
  const from = Math.min(0.5, Math.max(FROM, least));
  return [from, Math.max(0.5, Math.min(TO, 1 - least))];
}
/** A kept place of the line, or the middle for one that makes no sense, inside what this room holds. */
export function cutOf(cut: unknown, room: number): number {
  const [from, to] = limits(room), n = typeof cut === "number" && Number.isFinite(cut) ? cut : 0.5;
  return Math.min(to, Math.max(from, n));
}
/** The line under the hand, `x` px into the room: it stands there, also past its last place. `rest`: where it goes when it is let go here,
    or `close`: the page that goes then. */
export function pulled(x: number, room: number): { cut: number; rest: number; close?: Side } {
  const at = Math.min(1, Math.max(0, x / room)), off = at - 0.5, near = Math.abs(off) < HOLD, [from, to] = limits(room);
  const cut = near ? 0.5 + (off * Math.abs(off)) / HOLD : at; // slower toward the middle, and never a jump
  return { cut, rest: near ? 0.5 : cutOf(at, room), close: at < from - PAST ? "left" : at > to + PAST ? "right" : undefined };
}
/** The line moved by a key. */
export function keyed(key: string, cut: number, room: number): number | undefined {
  const [from, to] = limits(room);
  const n = { ArrowLeft: cut - 0.02, ArrowRight: cut + 0.02, Home: from, End: to, Enter: 0.5 }[key];
  return n === undefined ? undefined : cutOf(Math.round(n * 1000) / 1000, room);
}

// ---- A half shows its page smaller or larger, and never in another layout: at every place of the line it is laid out in one width, and the
// whole of it is scaled to the half.

/** The width a page is laid out in: half of the room, so with the line in the middle its words and buttons have the size they have alone.
    It follows the window and never the line. In a small window it is as narrow as the pages can stand, and in a very wide one a page is
    wide enough and grows instead. */
export const THIN = 800, WIDE = 1160;
export const likeOf = (room: number) => Math.round(Math.min(WIDE, Math.max(THIN, room / 2 - GAP / 2)));
/** No page is ever scaled smaller. */
const SMALL = LEAST / WIDE;
/** Where one half stands with the line at `cut`. The frame above the pages, `bar` px of it, keeps its size: the page is scaled around the
    line under it, so its words come up to the frame as they do in a normal window. Past the last place of the line the smaller half keeps
    its width, and the line runs over it. */
export type Place = { /** Its corner in the room */ x: number; y: number; z: number; /** Its own size, before the scale */ w: number; h: number; /** So much of it lies past the line, in its own px */ under: number };
export type Pair = { left: Place; right: Place };
export function placeAt(side: Side, cut: number, room: number, high: number, bar: number): Place {
  const [from, to] = limits(room), line = room * cut, gap = (GAP / 2) * Math.min(1, cut / from, (1 - cut) / (1 - to)); // beside a page that has all the room there is no gap
  const seen = Math.max(0, side === "left" ? line - gap : room - line - gap), least = room * (side === "left" ? from : 1 - to) - GAP / 2;
  const width = Math.max(seen, least), w = likeOf(room), z = width / w, y = bar - (bar / SMALL) * z;
  return { x: side === "left" ? 0 : room - width, y, z, w, h: (high - y) / z, under: (width - seen) / z };
}
export type Shut = { goes: Side; cut: number; places: Pair };
/** The line is under the hand past its last place: the page beside it shows from there on as when the other one closes. Or it would grow with
    the line, far past its size alone, and jump and shrink when the hand lets go. Coming back turns it round. */
export function pastAt(cut: number, room: number, high: number, bar: number): Shut | undefined {
  const [from, to] = limits(room), goes: Side | undefined = cut > to ? "right" : cut < from ? "left" : undefined;
  if (!goes) return;
  const last = goes === "right" ? to : from, at = (side: Side) => placeAt(side, last, room, high, bar);
  return { goes, cut: last, places: { left: at("left"), right: at("right") } };
}
/** One page closes. `from`: where the line stood then, and where both pages did. The one that goes stays as it is, and the line runs over it.
    The other one is laid out for the whole room at once, so only its place and its scale move and nothing is left to change at the end: its
    letters go from the size they have to the full one. `seen`: so much of a page shows, in its own px. */
export function shutAt(side: Side, goes: Side, cut: number, from: { cut: number; places: Pair }, room: number, high: number, bar: number): Place & { seen: number } {
  const was = from.places[side], now = placeAt(side, cut, room, high, bar), wide = (now.w - now.under) * now.z;
  if (side === goes) { const seen = Math.min(was.w, wide / was.z); return { ...was, under: was.w - seen, seen }; }
  const end = side === "left" ? 1 : 0, t = from.cut === end ? 1 : Math.min(1, Math.max(0, (cut - from.cut) / (end - from.cut)));
  const z = was.z + (1 - was.z) * t, y = bar - (bar / SMALL) * z;
  return { x: side === "left" ? 0 : room - wide, y, z, w: room, h: (high - y) / z, under: 0, seen: wide / z };
}
/** So much lower a page starts in a half, in its own px: `bar` is as high there as it is in the window (placeAt). */
export const dropOf = (bar: number) => bar / SMALL - bar;

/** A row of tabs stays so far from the edges of its half. */
export const EDGE = 12;
/** How much of a page that goes lies past the line, from 0 to 1. */
export const goneOf = ({ left, right }: Pair) => Math.min(1, Math.max(left.under / left.w, right.under / right.w));
/** Both rows of tabs have one size, wherever the line is, so they stand at one height. They get smaller with the smaller page, but later:
    small words are hard to press. `top`: the menu is the top bar, which leaves them less room over the page. While a page goes, the row of
    the other one comes to its full size. */
export function rowScale(two: Pair, top: boolean): number {
  const row = (z: number) => Math.min(1, z * (top ? 1.2 : 1.5));
  const least = row(Math.min(two.left.z, two.right.z)), stays = two.left.under ? two.right : two.left;
  return least + (row(stays.z) - least) * goneOf(two);
}
/** The row stands at the right end of its half, and clear of the window's own buttons, which take `corner` px of the window: so much room is
    kept at its right. `p` is its half in a `room`. */
export const endOf = (p: Place, side: Side, room: number, corner: number) => Math.max(EDGE, corner - (side === "right" ? 0 : room - p.x - (p.w - p.under) * p.z));

/** The foot of a row of tabs of scale `z` in the px of the page at `p`, where that page ends (strips.ts). It stands as SplitTabs.svelte puts it. */
export const footOf = (p: Place, z: number, top: boolean) => (z * (top ? 50 : 20) + (top ? 64 : 30) - p.y) / p.z;

// ---- The strips over a scrolled page (strips.ts)

/** The mask of a page with a strip of its own that stands: it ends at the foot of that strip, as far as its column goes, and the strip stays. */
type Hole = { x: number; y: number; w: number; h: number; round: number };
/** How much of a page is hidden behind the strips while a large picture runs under them, from 0 to 1. `left`: how far what stands under the
    picture is from the foot of the strips. The picture goes on behind them until its own foot, which is clear, comes by. */
export const veilAt = (left: number) => { const t = Math.min(1, Math.max(0, (230 - left) / 210)); return t * t * (3 - 2 * t); };
/** `holes`: what of the strip stays, when that is not the strip as one, such as the search and the buttons of a head but not its title. */
export function maskWith(s: Hole & { to: number; holes?: Hole[] }): string {
  const fade = (foot: string) => `linear-gradient(rgb(0 0 0 / calc(1 - var(--veil))) ${foot}, #000 calc(${foot} + 14px))`;
  const hole = (h: Hole) => `url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg'%3E%3Crect width='100%25' height='100%25' rx='${h.round}'/%3E%3C/svg%3E") ${h.x}px ${h.y}px / ${h.w}px ${h.h}px no-repeat`;
  const under = `${fade(`${s.y + s.h}px`)} 0 0 / ${s.to}px 100% no-repeat`, beside = `${fade("var(--foot)")} ${s.to}px 0 / 100% 100% no-repeat`;
  return [...(s.holes ?? [s]).map(hole), under, beside].join(", ");
}

export type Side = "left" | "right";
export const across = (s: Side): Side => (s === "left" ? "right" : "left");
/** What stands where, by the id of its page. `left` alone: one page. */
export type Stand<T> = { left: T; right?: T };

/** A page is let go on a side: who stands beside it. A page never stands on both sides, so when it stood on the other one the two change
    places. `last`: the page before, for one that is put beside itself. */
export function beside<T extends { id: string }>(was: Stand<T>, page: { id: string }, side: Side, last: T | undefined): T | undefined {
  if (!was.right) return was.left.id === page.id ? (last && last.id !== page.id ? last : undefined) : was.left;
  const other = was[across(side)]!;
  return other.id === page.id ? was[side]! : other;
}

/** The addresses one half was on, for Back and Forward in it alone. */
export class Way<T = string> {
  back: T[] = [];
  ahead: T[] = [];
  /** It goes on from `was`. */
  on(was: T) { this.back.push(was); if (this.back.length > 50) this.back.shift(); this.ahead = []; }
  /** Back (-1) or Forward (1) from `was`: the address, undefined when there is none. */
  go(by: -1 | 1, was: T): T | undefined {
    const from = by < 0 ? this.back : this.ahead, to = by < 0 ? this.ahead : this.back;
    const at = from.pop();
    if (at !== undefined) to.push(was);
    return at;
  }
}

// ---- Sizes of the window in a half (half-css.ts)

const VIEW = /(\d)[dsl]?v([wh])\b/g;
/** A rule that measures by the window. */
export const byWindow = (css: string) => css.search(VIEW) >= 0;
/** The menu beside a page in a window. */
export const SIDE = 224;
/** What a window gets that is narrower than usual, a half gets too when it is as narrow as the page of such a window, beside its menu: the
    same question asked of the half. Undefined for every other question. The layout of a phone, 720 px, is about the window alone. */
export function halfQuery(media: string): string | undefined {
  const all = media.split(/\s+and\s+/).map((c) => /^\((?:(max|min)-width: *|width *(<=|>=) *)([\d.]+)px\)$/.exec(c.trim())); // the second way is how the built app writes it
  if (!all.every((c) => !!c) || !all.some((c) => (c[1] === "max" || c[2] === "<=") && +c[3] > 720)) return;
  return all.map((c) => `(${c[1] ?? (c[2] === "<=" ? "max" : "min")}-width: ${Math.max(0, +c[3] - SIDE)}px)`).join(" and ");
}
/** Sizes of the window become sizes of the half. */
export const halfSizes = (css: string) => css.replace(VIEW, "$1cq$2");
