// Where a thing goes that was only named: "milk" to the groceries, "headphones" to the album for tech. The same rules and the same
// words as src-tauri/src/shopping/place.rs, which places what comes by voice and Jarvis. Both are tested with one list of names.
import words from "./words.json" with { type: "json" };

type Album = { name: string; role: string };
/** `album` "" says that no album fits, so the page asks. */
export type Place = { groceries: true } | { groceries: false; album: string };

export const folded = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
/** One word without accents, capitals and its plural. */
function one(word: string): string {
  const w = folded(word);
  if (w.length > 4 && w.endsWith("ies")) return `${w.slice(0, -3)}y`;
  if (/..(?:ss|sh|ch|x)es$/.test(w)) return w.slice(0, -2);
  if (/(?:ss|us|is)$/.test(w)) return w;
  return w.length > 2 && w.endsWith("s") ? w.slice(0, -1) : w;
}
export const wordsOf = (t: string) => t.split(/[^\p{L}\p{N}]+/u).filter(Boolean).map(one);
const set = (l: string[]) => new Set(l.map(one));
const LISTS = (["clothes", "accessories", "tech", "other"] as const).map((k) => [k, set(words[k])] as const);
const SKIP = set(words.skip), ALWAYS = set(words.always), FOOD = words.groceries.map((g) => wordsOf(g).join(" "));
const of = (w: string) => LISTS.find(([, l]) => l.has(w))?.[0];

/** The words that say what it is: the last one before "for", "with" and the like. "Pair of jeans" is jeans. */
function head(all: string[]): string[] {
  const from = all.indexOf("of"), own = from >= 0 && from + 1 < all.length ? all.slice(from + 1) : all;
  const stop = own.findIndex((w, i) => i > 0 && words.until.includes(w)), end = stop < 0 ? own.length : stop;
  const last = own.slice(0, end).findLastIndex((w) => !SKIP.has(w) && !/^\d+$/.test(w));
  return own.slice(0, last < 0 ? end : last + 1);
}

export function place(name: string, albums: Album[]): Place {
  const all = head(wordsOf(name)), last = all.at(-1), end = all.join(" ");
  if (!last || FOOD.some((g) => end.endsWith(g))) return { groceries: true };
  const own = albums.filter((a) => !a.role), called = own.find((a) => wordsOf(a.name).includes(last));
  if (called) return { groceries: false, album: called.name }; // "Books" for a book
  const kind = of(last) ?? all.filter((w) => ALWAYS.has(w)).map(of).find(Boolean);
  if (!kind) return { groceries: true };
  const names = ((words.albums as Record<string, string[]>)[kind] ?? []).map(folded);
  const a = (kind === "clothes" && albums.find((a) => a.role === "clothes")) || own.find((a) => names.includes(folded(a.name).trim()));
  return { groceries: false, album: a ? a.name : "" };
}
