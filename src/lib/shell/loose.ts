// Typed words that live in memory alone, whether their field shows or not: a line half typed, a question that did not go out.
const all = new Set<() => string>();
type Named = { words: () => string; get: () => unknown; put: (v: any) => void };
const named = new Map<string, Named>();
let waits: Record<string, unknown> = {}; // what an earlier window left behind, for places that this one has not loaded yet
function give(name: string) {
  const at = named.get(name), v = waits[name];
  if (!at || v === undefined) return;
  delete waits[name];
  if (!at.words().trim()) try { at.put(v); } catch {} // a file from another version
}
/** `words` gives what is typed there now. It is asked as long as the app lives. With a `name` the words come back to their place after a
    crash (left.svelte.ts): `get` is all that was typed there, and `put` sets it again. */
export const loose = {
  add(words: () => string, name = "", get: () => unknown = words, put?: (v: any) => void) {
    all.add(words);
    if (name && put) { named.set(name, { words, get, put }); give(name); }
  },
};
/** Each place with words, by its name, and those that still wait for theirs. */
export const placed = () => ({ ...waits, ...Object.fromEntries([...named].filter(([, x]) => x.words().trim()).map(([name, x]) => [name, x.get()])) });
export const waiting = () => ({ ...waits });
/** Words that have no place to go back to. */
export const placeless = () => { const own = new Set([...named.values()].map((x) => x.words)); return [...all].filter((w) => !own.has(w)).map((w) => w().trim()).filter(Boolean); };
export function comeBack(v: Record<string, unknown>) { waits = { ...v }; for (const name of Object.keys(v)) give(name); }
export const anyLoose = () => [...all].some((words) => words().trim());

/** What runs in this window and ends with it: the terminal of Jarvis. Each gives its name, "" when nothing runs. */
export const runs = new Set<() => string>();
export const running = () => [...runs].map((name) => name()).find(Boolean) ?? "";
