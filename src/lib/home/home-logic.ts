// Pure date maths for what comes back in Self-care, and the names of clothes and shops for Shopping. No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtDate } from "../fmt.ts";

// Local-date helpers as in plan-logic.ts, copied because a node test cannot import it without a `.ts` path that svelte-check refuses.
const parse = (s: string) => { const [y, m, d] = s.split("-").map(Number); return new Date(y, m - 1, d); };
const ymd = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
const plus = (s: string, n: number) => { const d = parse(s); d.setDate(d.getDate() + n); return ymd(d); };

export type JobDates = { last: string | null; days: number };

/** The day a job is next due; null when it was never done (due now). */
export const nextDue = (j: JobDates) => (j.last ? plus(j.last, j.days) : null);

export const isDue = (j: JobDates, today: string) => {
  const n = nextDue(j);
  return n === null || n <= today;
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

/** How a thing stands: "new" when it was never done, "fresh", "soon" in the last quarter of its time, then "due". `part` fills its ring. */
export function signOf(j: JobDates, today: string): { state: "new" | "fresh" | "soon" | "due"; part: number; says: string } {
  if (!j.last) return { state: "new", part: 1, says: "not done yet" };
  const gone = Math.round((parse(today).getTime() - parse(j.last).getTime()) / 864e5) / j.days; // a day of 23 hours is a day too
  const part = Math.max(0, Math.min(1, gone));
  if (gone < 1) return { state: gone >= 0.75 && j.days > 4 ? "soon" : "fresh", part, says: nextText(j, today) };
  return { state: "due", part, says: gone < 1.5 ? "time for it again" : gone < 2.5 ? "a little dusty" : "quite dusty" };
}

/** The size of a picture with its longest side at `most`; a smaller one keeps its own. */
export function fitIn(width: number, height: number, most: number): { w: number; h: number } {
  const k = Math.min(1, most / Math.max(width, height, 1));
  return { w: Math.max(1, Math.round(width * k)), h: Math.max(1, Math.round(height * k)) };
}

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
/** The paper cover for a piece without a picture: its name says what it is, else a label with its first letter. */
export const wearKind = (name: string) => KINDS.find((k) => k[1].test(name))?.[0] ?? "any";
