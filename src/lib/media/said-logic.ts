// The words for a title he has as files: how far he is, and what its rows and its button say. No Tauri or $lib imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { bytes, clock, counted, span, type Prog } from "./lib-logic.ts";
// @ts-ignore
import { kindWord as word } from "./foryou-logic.ts";

type File = { rel: string; size: number; kind: string };
type Title<E extends File = File> = { /** movie, series, anime, manga, comic, or "" for a video */ kind: string; items: E[] };
type Places = Record<string, Prog>;

/** What stands above the name of a title. */
export const kindWord = (kind: string) => (kind ? word(kind) : "Video");
export const isRead = (kind: string) => kind === "manga" || kind === "comic";
const parts = (n: number, kind: string) => `${n} ${isRead(kind) ? "chapter" : "episode"}${n === 1 ? "" : "s"}`;
const said = (...all: (string | false)[]) => all.filter(Boolean).join(" · ");
/** Where a place counts as begun: 5 seconds, or page 2. */
export const beganAt = (kind: string) => (isRead(kind) ? 2 : 5);

/** How many of its files he has finished, and what the main button says. */
export const doneOf = (items: { rel: string; kind: string }[], prog: Places) => counted(items).filter((e) => prog[e.rel]?.done).length;
export const begunOf = ({ kind, items }: Title, prog: Places) => items.some((e) => prog[e.rel]?.done || (prog[e.rel]?.pos ?? 0) >= beganAt(kind));
export const ctaOf = (t: Title, prog: Places) => (!begunOf(t, prog) ? "Start" : doneOf(t.items, prog) < counted(t.items).length ? "Continue" : isRead(t.kind) ? "Read again" : "Watch again");

/** The line under the name, and how full the bar is: -1 for no bar. `at` is the file that the button opens, `going`: he has begun.
    `lengthOf` gives seconds, 0 when nobody knows. */
export function saidOf({ kind, items }: Title, at: number, going: boolean, prog: Places, lengthOf: (rel: string) => number): { note: string; ratio: number } {
  const e = items[at], all = counted(items), n = all.length, p = e && prog[e.rel], seen = doneOf(items, prog);
  if (!e) return { note: "", ratio: -1 };
  const single = kind === "movie" || !kind, long = isRead(kind) ? 0 : lengthOf(e.rel);
  if (n && seen === n) return { note: single ? said("Watched", !!long && span(long)) : `${parts(n, kind)} · all ${isRead(kind) ? "read" : "watched"}`, ratio: -1 };
  const pos = !p || p.done || p.pos < beganAt(kind) ? 0 : p.pos;
  if (isRead(kind)) return { note: going ? said(`Chapter ${all.indexOf(e) + 1} of ${n}`, !!pos && `page ${pos}`) : parts(n, kind), ratio: going ? seen / n : -1 };
  const rest = !pos ? (long ? span(long) : bytes(e.size)) : long > pos ? `${span(long - pos)} left` : `Stopped at ${clock(pos)}`;
  if (single) return { note: rest, ratio: pos && long > pos ? pos / long : -1 };
  return { note: said(going ? `Episode ${at + 1} of ${n}` : parts(n, kind), !!pos && rest), ratio: going ? seen / n : -1 };
}

/** `1. The invitation`. A name that says its own number, like "Episode 4", "S01E04" or "04 The letter", stays as it is. */
export const rowName = (name: string, n: number) => (/^\W*(\d|(s\d+\s*)?(e|ep|episode|chapter|ch|issue|vol|volume|part|floor)[\s.#_-]*\d)/i.test(name) ? name : `${n}. ${name}`);

/** The line under the name of a row, and how full its bar is. */
export function rowSaid(kind: string, p: Prog | undefined, long = 0): { note: string; ratio: number } {
  const pos = p && !p.done && p.pos >= beganAt(kind) ? p.pos : 0;
  if (isRead(kind)) return { note: p?.done ? "Read" : pos ? `Page ${pos}` : "", ratio: -1 };
  return { note: long > pos ? said(span(long), !!pos && `${span(long - pos)} left`) : pos ? `Stopped at ${clock(pos)}` : "", ratio: pos && long > pos ? pos / long : -1 };
}

const FORMATS: Record<string, string> = { dir: "Folder of pictures" };
/** What is known of its files. A folder has no size, so then the size of the whole is not known. */
export function factsOf({ kind, items }: Title, prog: Places, lengthOf: (rel: string) => number): [string, string | false][] {
  const seen = doneOf(items, prog), n = counted(items).length, longs = isRead(kind) ? [] : items.map((e) => lengthOf(e.rel)), sum = (l: number[]) => l.reduce((a, b) => a + b, 0);
  return [
    [isRead(kind) ? "Read" : "Seen", kind !== "movie" && `${seen} of ${n}`],
    ["Length", !!longs.length && longs.every((l) => l > 0) && span(sum(longs))],
    ["Size", items.every((e) => e.size > 0) && bytes(sum(items.map((e) => e.size)))],
    ["Format", [...new Set(items.map((e) => FORMATS[e.kind] ?? e.kind.toUpperCase()))].join(", ")],
  ];
}

/** The seasons in the order of the files. One alone needs no choice. */
export const seasonsOf = (items: { sub: string }[]) => { const all = [...new Set(items.map((e) => e.sub))]; return all.length > 1 ? all : []; };

/** Which rows of a list lie in view, with a few more at both ends so Tab always finds the next: from this one up to, not with, that one.
    `top` is how far the list has gone up past the top of the view. A list of 100 or fewer is built whole, `cols` of them in a row. */
export function rowsIn(n: number, top: number, view: number, h: number, cols = 1): [number, number] {
  if (n * cols <= 100) return [0, n];
  const from = Math.min(n - 1, Math.max(0, Math.floor(top / h) - 6));
  return [from, Math.min(n, Math.max(from + 1, Math.ceil((top + view) / h) + 6))];
}
