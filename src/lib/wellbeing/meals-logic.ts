// Pure meal and aisle lists for the Meals page. No Tauri or $lib imports, so `npm test` runs it.
export const SLOTS = ["Breakfast", "Lunch", "Dinner", "Snacks"];
/** The part of what is in the house that belongs to no meal: oil, rice, soap. What was bought goes here. */
export const CUPBOARD = "Cupboard";
export const KITCHEN = [...SLOTS, CUPBOARD];
export const AISLES = ["Produce", "Dairy + eggs", "Meat + fish", "Pantry", "Frozen", "Bakery", "Household", "Other"];

export type Grocery = { aisle: string; text: string; done: boolean };

/** Items grouped by aisle: the usual aisles first in shop order, then any aisle added by hand. "bakery" and "Bakery" are one. */
export function byAisle(items: Grocery[]) {
  const groups = new Map<string, { aisle: string; items: Grocery[] }>(AISLES.map((aisle) => [aisle.toLowerCase(), { aisle, items: [] }]));
  for (const i of items) {
    const k = i.aisle.toLowerCase();
    if (!groups.has(k)) groups.set(k, { aisle: i.aisle, items: [] });
    groups.get(k)!.items.push(i);
  }
  return [...groups.values()].filter((g) => g.items.length);
}

// ---- The recipe book, and the usual shop ----

type Thing = { text: string; aisle: string };
type Dish = { name: string; ingredients: Thing[] };

const UNIT = "(?:kg|g|ml|cl|l|tbsp|tsp|tablespoons?|teaspoons?|cups?|cans?|tins?|packs?|bunch(?:es)?|cloves?|slices?|handfuls?|pinch(?:es)?|glass(?:es)?|pints?|jars?|sticks?|heads?|oz|lbs?|loa(?:f|ves)|dash(?:es)?|knobs?|sprigs?|stalks?|bottles?|box(?:es)?|litres?)\\b\\.?\\s*";
const AMOUNT = new RegExp(`^(?:[\\d¼½¾⅓⅔.,/x\\s-]*[\\d¼½¾⅓⅔](?:\\s*(?:${UNIT}){1,2}|\\s+)|an?\\s+${UNIT})(?:of )?`, "i");
/** "200 g flour, sifted" is "flour": the thing itself, as it is bought. */
export const thing = (text: string) => text.replace(/\(.*?\)/g, " ").replace(/,(?!\d).*$/, "").trim().replace(AMOUNT, "").replace(/\s+/g, " ").trim() || text.trim();
const one = (w: string) => (/^chil+(?:i|y|ie)(?:e?s)?$/.test(w) ? "chilli" : /ies?$/.test(w) && w.length > 4 ? w.replace(/ies?$/, "y") : /(?:lea|loa|hal|kni)ves$/.test(w) ? `${w.slice(0, -3)}f` : /(?:o|sh|ch|x|ss)es$/.test(w) ? w.slice(0, -2) : /[^su]s$/.test(w) ? w.slice(0, -1) : w);
/** "garlic cloves" is garlic, but "cloves" alone is the spice. */
const PIECE = /^(?:clove|head|sprig|stalk)$/;
/** One key for "2 Eggs", "egg" and "eggs, beaten". Only the same thing has the same key: butter is not peanut butter. `thing_key` in wellbeing.rs does the same: tests/fixtures/things.txt. */
export const sameKey = (text: string) => thing(text).toLowerCase().normalize("NFD").replace(/\p{M}/gu, "").split(/[^\p{L}\p{N}]+/u).filter((w) => w && !/^(?:fresh|large|small|medium|ripe)$/.test(w)).map(one).filter((w, i, all) => !i || i < all.length - 1 || !PIECE.test(w)).join(" ");

/** The keys of what is in the house: used-up things are not. Water always is. */
export const atHome = (kitchen: Grocery[]) => new Set(["water", ...kitchen.filter((k) => !k.done && KITCHEN.some((s) => s.toLowerCase() === k.aisle.toLowerCase())).map((k) => sameKey(k.text))]);
/** What a recipe still needs. A dish that is in the house itself, such as the rest of a soup, needs nothing. */
export const missing = <R extends Dish>(r: R, home: Set<string>) => (home.has(sameKey(r.name)) ? [] : r.ingredients.filter((i) => !home.has(sameKey(i.text))));

export type By = "name" | "time" | "home" | "new";
export const ORDERS: { value: By; label: string }[] = [{ value: "name", label: "By name" }, { value: "home", label: "What I have" }, { value: "time", label: "Quickest" }, { value: "new", label: "Newest" }];
type Own = Dish & { tags: string[]; time: number | null; star: boolean; mtime: number };
/** The recipe book in an order, the favourites first. `q` looks in the name, the tags and the ingredients. "What I have": the one that needs the
    least first; one without ingredients cannot tell, so it comes last. */
export function inBook<R extends Own>(recipes: R[], kitchen: Grocery[], by: By, q = ""): { recipe: R; needs: Thing[] }[] {
  const home = atHome(kitchen), words = q.toLowerCase().split(/\s+/).filter(Boolean);
  const rank = (r: R, needs: Thing[]) => (by === "time" ? (r.time ?? 1e6) : by === "new" ? -r.mtime : by === "home" ? (r.ingredients.length ? needs.length : 1e6) : 0);
  return recipes.filter((r) => { const all = [r.name, ...r.tags, ...r.ingredients.map((i) => i.text)].join(" ").toLowerCase(); return words.every((w) => all.includes(w)); })
    .map((recipe) => ({ recipe, needs: missing(recipe, home) }))
    .sort((a, b) => Number(b.recipe.star) - Number(a.recipe.star) || rank(a.recipe, a.needs) - rank(b.recipe, b.needs) || a.recipe.name.localeCompare(b.recipe.name));
}

/** "You have it all", "Buy basil", "Buy beans and rice", "Buy 4 things", or "All on your list". `list` is what is to buy, ticked once it is bought. */
export function needText(r: Dish, needs: Thing[], list: Grocery[] = []) {
  const on = new Set(list.map((g) => sameKey(g.text))), open = new Set(list.filter((g) => !g.done).map((g) => sameKey(g.text)));
  if (needs.length && needs.every((i) => on.has(sameKey(i.text)))) return needs.some((i) => open.has(sameKey(i.text))) ? "All on your list" : "All bought";
  const n = needs.filter((i) => !on.has(sameKey(i.text))).map((i) => thing(i.text)).map((t) => (/^\p{Lu}\p{Ll}/u.test(t) ? t[0].toLowerCase() + t.slice(1) : t));
  return !r.ingredients.length ? "" : !n.length ? "You have it all" : n.length < 3 ? `Buy ${n.join(" and ")}` : `Buy ${n.length} things`;
}

/** One press on "The usual": `add` is what goes on the list, `home` is what stays off it because it is still in the house. */
export function usualShop(usual: Grocery[], kitchen: Grocery[], list: Grocery[]) {
  const home = atHome(kitchen), on = new Set(list.map((g) => sameKey(g.text))), rest = usual.filter((u) => !on.has(sameKey(u.text)));
  return { add: rest.filter((u) => !home.has(sameKey(u.text))), home: rest.filter((u) => home.has(sameKey(u.text))) };
}
/** "Olive oil is still at home." or "Olive oil, rice and 2 more are still at home." */
export function stillHome(names: string[]) {
  if (!names.length) return "";
  const [first, ...more] = names.map(thing), shown = [first, ...more.slice(0, 2)], left = names.length - shown.length;
  const all = left ? [...shown, `${left} more`] : shown;
  return `${all.length > 1 ? `${all.slice(0, -1).join(", ")} and ${all.at(-1)}` : first} ${names.length > 1 ? "are" : "is"} still at home.`;
}

// ---- The times in a step ----

const NUM = "(?:(?:\\d+\\s+)?\\d+/\\d+|\\d*\\s*[¼½¾⅓⅔]|\\d+(?:[.,]\\d+)?)(?:\\s+and\\s+a\\s+half)?", TO = `(${NUM})(?:\\s*(?:-|–|to|or)\\s*${NUM})?\\s*-?`;
const AND = `(?:\\s*(?:and\\s*)?(${NUM})\\s*(?:minutes?|mins?|m)\\b|(\\s+and\\s+a\\s+half)\\b)?`;
const TIME = new RegExp(`(?<![\\p{L}\\d.,]|\\d/)(?:${TO}(?:hours?|hrs?|h)\\b${AND}|${TO}(?:minutes?|mins?)\\b|${TO}(?:seconds?|secs?)\\b|(three\\s+quarters|a\\s+quarter|quarter|half)(?:\\s+of)?\\s+an\\s+hour\\b|(an\\s+hour)\\b${AND}|(\\d+)h(\\d{1,2})(?:\\s*(?:minutes?|mins?|m))?\\b)`, "giu");
const PART: Record<string, number> = { "⅛": 1 / 8, "¼": 1 / 4, "½": 1 / 2, "¾": 3 / 4, "⅓": 1 / 3, "⅔": 2 / 3 };
/** "8", "1,5", "1/2", "1 1/2", "1½" and "2 and a half" as a number. */
export function num(s = "0") {
  const m = /^(\d+(?:[.,]\d+)?(?!\d*\/))?\s*(?:(\d+)\/(\d+)|([⅛¼½¾⅓⅔]))?(\s+and\s+a\s+half)?$/u.exec(s.trim());
  return m ? Number((m[1] ?? "0").replace(",", ".")) + (m[2] && +m[3] ? +m[2] / +m[3] : 0) + (PART[m[4]] ?? 0) + (m[5] ? 0.5 : 0) : 0;
}
/** A step in pieces: plain words, and times with their seconds. Of "8 to 10 minutes" the first number counts: look early, burn nothing. */
export function timesIn(step: string): { text: string; secs: number }[] {
  const out: { text: string; secs: number }[] = [];
  let at = 0;
  for (const m of step.matchAll(TIME)) {
    const [, h, hMin, hHalf, min, sec, quarter, one, oneMin, oneHalf, short, shortMin] = m; // the last two of "1h30"
    const hours = quarter ? (/^t/i.test(quarter) ? 0.75 : /^h/i.test(quarter) ? 0.5 : 0.25) : (one ? 1 : num(h ?? short)) + (hHalf || oneHalf ? 0.5 : 0);
    const secs = Math.round(hours * 3600 + num(hMin ?? oneMin ?? shortMin) * 60 + num(min) * 60 + num(sec));
    if (secs < 1 || secs > 86_400) continue; // a day and more, such as a dough that rests, is no timer
    if (m.index > at) out.push({ text: step.slice(at, m.index), secs: 0 });
    out.push({ text: m[0], secs });
    at = m.index + m[0].length;
  }
  if (at < step.length) out.push({ text: step.slice(at), secs: 0 });
  return out;
}
/** What was said at the stove: a few words with one of the three in them. Talk in the kitchen and a song are longer, and mean nothing. */
export function saidOf(text: string): "next" | "back" | "timer" | "" {
  const w = text.toLowerCase().replace(/[^\p{L} ]/gu, " ").split(/\s+/).filter(Boolean), one = (...all: string[]) => w.some((x) => all.includes(x));
  if (!w.length || w.length > 4 || one("not", "don't", "no")) return "";
  const got = ([["next", one("next", "necks", "done", "continue")], ["back", one("back", "previous")], ["timer", one("timer", "timers")]] as const).filter((x) => x[1]);
  return got.length === 1 ? got[0][0] : "";
}
/** The time field of a recipe in whole minutes: "35", "35 min", "1 1/2 hours". Null when it is empty, NaN when it is no time. */
export function minutesOf(text: string): number | null {
  const t = text.trim();
  if (!t) return null;
  const n = /^\d{1,5}$/.test(t) ? Number(t) : timesIn(t).length === 1 ? timesIn(t)[0].secs / 60 : NaN;
  return n >= 1 ? Math.round(n) : NaN;
}
/** "3:05" or "1:02:05"; a started second counts whole, so 0:00 is the end. */
export function clock(ms: number) {
  const s = Math.max(0, Math.ceil(ms / 1000)), two = (n: number) => String(n).padStart(2, "0"), h = Math.floor(s / 3600);
  return h ? `${h}:${two(Math.floor((s % 3600) / 60))}:${two(s % 60)}` : `${Math.floor(s / 60)}:${two(s % 60)}`;
}
