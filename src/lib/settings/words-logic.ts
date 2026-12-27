// Pure helpers for the word lists on Settings. No Svelte or Tauri here: tests import it.

/** The lists as they stand in the file: what he types and what is written, what speech hears and what is written, the words that
 *  are right, and the ones speech favours. */
export type Lists = { typing?: { typed: string; written: string }[]; fixes?: { written: string; heard: string }[]; spelling?: string[]; prioritise?: string[]; last?: string };
/** One of "Your words": the word, what he types for it, and how it is heard. */
export type Mine = { word: string; typed: string[]; heard: string[] };
/** All of them as one list, A to Z, each word once with all it has. */
export function yourWords(w: Lists | null): Mine[] {
  const all = new Map<string, Mine>();
  const of = (word: string) => all.get(word) ?? all.set(word, { word, typed: [], heard: [] }).get(word)!;
  for (const s of [...(w?.spelling ?? []), ...(w?.prioritise ?? [])]) of(s);
  for (const p of w?.typing ?? []) of(p.written).typed.push(p.typed);
  for (const f of w?.fixes ?? []) { const m = of(f.written); for (const x of split(f.heard)) if (!m.heard.includes(x)) m.heard.push(x); }
  return [...all.values()].sort((a, b) => a.word.localeCompare(b.word, undefined, { sensitivity: "base" }) || (a.word < b.word ? -1 : 1));
}

/** What stands in a field for more than one: he may write a comma or the bar of the file between them. */
export const split = (text: string): string[] => text.split(/[|,]/).map((x) => x.trim()).filter(Boolean);

/** The words of the last dictation, without their punctuation, each once, in order. */
export function lastWords(text: string): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (const raw of text.split(/\s+/)) {
    const w = raw.replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, "");
    if (w && !seen.has(w.toLowerCase())) {
      seen.add(w.toLowerCase());
      out.push(w);
    }
  }
  return out;
}

/** The forms to show. Pieces of letters of an older list still work and are not shown. */
export function shownForms(heard: string[]): string[] {
  const words = heard.filter((f) => !spelled(f));
  return words.length ? words : heard;
}

/** True for a form said letter by letter, like "p z g" or "g l a" (a dot or space between single letters). Dictation knows those by itself. */
export const spelled = (form: string): boolean => /^(?:[a-z]\\?\.? ?){2,}$/i.test(form.trim()) && form.trim().split(/[\s.\\]+/).filter(Boolean).every((p) => p.length === 1);

/** The words that hold the search in any of their parts, case ignored. */
export const matchWords = (all: Mine[], q: string): Mine[] => {
  const s = q.trim().toLowerCase();
  return s ? all.filter((m) => [m.word, ...m.typed, ...m.heard].some((x) => x.toLowerCase().includes(s))) : all;
};
