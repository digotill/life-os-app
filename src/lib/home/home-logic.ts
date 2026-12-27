// Pure date maths for Cleaning, and the names of clothes and shops for Shopping. No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtDate } from "../fmt.ts";

// Local-date helpers as in plan-logic.ts, copied because a node test cannot import it without a `.ts` path that svelte-check refuses.
const parse = (s: string) => { const [y, m, d] = s.split("-").map(Number); return new Date(y, m - 1, d); };
const ymd = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
const plus = (s: string, n: number) => { const d = parse(s); d.setDate(d.getDate() + n); return ymd(d); };
const monday = (s: string) => plus(s, -((parse(s).getDay() + 6) % 7));

export type JobDates = { last: string | null; days: number };

/** The day a job is next due; null when it was never done (due now). */
export const nextDue = (j: JobDates) => (j.last ? plus(j.last, j.days) : null);

export const isDue = (j: JobDates, today: string) => {
  const n = nextDue(j);
  return n === null || n <= today;
};

/** Jobs whose last date falls in this week, Monday to today. */
export const doneThisWeek = (jobs: JobDates[], today: string) => {
  const mon = monday(today);
  return jobs.filter((j) => j.last && j.last >= mon && j.last <= today).length;
};

/** Most overdue first; never done before everything. */
export const byDue = (a: JobDates, b: JobDates) => (nextDue(a) ?? "").localeCompare(nextDue(b) ?? "");

/** "due now", or "next 6 Jan", with the year only when it is so far away that the day alone could mean this year. */
export function nextText(j: JobDates, today: string) {
  const n = nextDue(j);
  if (n === null || n <= today) return "due now";
  const o: Intl.DateTimeFormatOptions = { day: "numeric", month: "short" };
  if (n > plus(today, 330)) o.year = "numeric";
  return `next ${fmtDate(parse(n), o)}`;
}

/** "Next is wipe benches, tomorrow" or "Next is BBQ grill, Tue 29 Dec": a day and a name in capitals keep their letters. */
export const nextSays = (name: string, day: string) =>
  `Next is ${/^\p{Lu}(?!\p{Lu})/u.test(name) ? name[0].toLowerCase() + name.slice(1) : name}, ${/^To/.test(day) ? day.toLowerCase() : day}`;

/** How dusty a room is, 0 to 1: the middle of how far each of its jobs is on the way to its next time. A room with a job to do
    is never less than "a bit dusty". It knows no "late": more than due is the same as due. */
export function dust(jobs: JobDates[], today: string): number {
  if (!jobs.length) return 0;
  const gone = (j: JobDates) => (j.last ? Math.min(1, Math.max(0, Math.round((parse(today).getTime() - parse(j.last).getTime()) / 864e5) / Math.max(1, j.days))) : 1);
  const mean = jobs.reduce((n, j) => n + gone(j), 0) / jobs.length;
  return jobs.some((j) => isDue(j, today)) ? Math.max(0.7, mean) : Math.min(0.69, mean);
}
export const dustWord = (d: number) => (d < 0.35 ? "fresh" : d < 0.7 ? "fine" : d < 0.95 ? "a bit dusty" : "dusty");

/** The size of a picture with its longest side at `most`; a smaller one keeps its own. */
export function fitIn(width: number, height: number, most: number): { w: number; h: number } {
  const k = Math.min(1, most / Math.max(width, height, 1));
  return { w: Math.max(1, Math.round(width * k)), h: Math.max(1, Math.round(height * k)) };
}

/** A key for each line of a list: its text, and a number when the same text stands there twice. It does not hold the line
    number: after a delete every later card would be built again and load its photo again. */
export function keysOf<T extends { raw: string }>(list: T[]): Map<T, string> {
  const n = new Map<string, number>();
  return new Map(list.map((p) => { const k = n.get(p.raw) ?? 0; n.set(p.raw, k + 1); return [p, k ? `${p.raw}\n${k}` : p.raw]; }));
}

export const CATEGORIES = ["Tops", "Bottoms", "Outerwear", "Shoes", "Accessories"];
/** The five rack tabs, then any other category already in closet.md ("Dresses", "Other") so no piece is hidden. */
export const rackTabs = (pieces: { category: string }[]) => [...CATEGORIES, ...new Set(pieces.map((p) => p.category || "Other"))].filter((c, i, a) => a.indexOf(c) === i);

// ---- Links and names ----

/** The shop of a link: "https://www.shop.com/dress" is "shop.com". */
export const shopOf = (link: string) => { try { return new URL(link).hostname.replace(/^www\./, ""); } catch { return ""; } };
/** What is typed in the one field of Shopping is a link, and not a name. "Dr. Martens" is a name. */
export const isLink = (s: string) => /^(?:https?:\/\/\S+|(?:[\w-]+\.)+[a-z]{2,}\/\S*|www\.\S+\.\S+)$/i.test(s.trim());

const KINDS: [string, RegExp][] = [
  ["boot", /\b(boots?|booties|wellies)\b/i],
  ["shoe", /\b(shoes?|sneakers?|trainers?|sandals?|heels?|loafers?|flats|slippers?|footwear)\b/i],
  ["dress", /\b(dress(es)?|gowns?|jumpsuits?|playsuits?)\b/i],
  ["coat", /\b(coats?|jackets?|outerwear|parkas?|blazers?|raincoats?|gilets?)\b/i],
  ["bottom", /\b(bottoms?|trousers|jeans|skirts?|shorts|leggings|joggers|pants|chinos)\b/i],
  ["bag", /\b(bags?|totes?|backpacks?|purses?|clutch(es)?|rucksacks?|suitcases?)\b/i],
  ["knit", /\b(knits?|knitwear|jumpers?|sweaters?|pullovers?|cardigans?|turtlenecks?|hoodies?|sweatshirts?)\b/i],
  ["top", /\b(t-?shirts?|tees?|tank tops?)\b/i],
  ["shirt", /\b(shirts?|blouses?|polos?)\b/i],
  ["top", /\b(tops?|vests?)\b/i],
];
/** The paper cover for a piece without a picture: its name says what it is, else its category, else a label with its first letter. */
export const wearKind = (name: string, category: string) => (KINDS.find((k) => k[1].test(name)) ?? KINDS.find((k) => k[1].test(category)))?.[0] ?? "any";
