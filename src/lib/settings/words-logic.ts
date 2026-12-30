// Pure helpers for the Dictionary of PC > Settings. No Svelte or Tauri here: tests import it.

/** The lists as they stand in the file: what he types and what is written, what speech hears and what is written, the words that
 *  are right, and the ones speech favours. `line` is the line of the file itself. */
export type Lists = { typing?: { written: string; line: string }[]; fixes?: { written: string; line: string }[]; spelling?: string[]; prioritise?: string[]; last?: string };
/** A section of the file and one of its lines. */
export type Line = [section: string, line: string];

/** Every word of the lists once, A to Z. */
export const dictionary = (w: Lists | null): string[] =>
  [...new Set([...(w?.spelling ?? []), ...(w?.prioritise ?? []), ...[...(w?.typing ?? []), ...(w?.fixes ?? [])].map((x) => x.written)])]
    .sort((a, b) => a.localeCompare(b, undefined, { sensitivity: "base" }) || (a < b ? -1 : 1));

/** All that goes with a word, so that Undo can put it back. */
export const linesOf = (w: Lists | null, word: string): Line[] => [
  ...(w?.typing ?? []).filter((x) => x.written === word).map((x): Line => ["typing", x.line]),
  ...(w?.fixes ?? []).filter((x) => x.written === word).map((x): Line => ["words", x.line]),
  ...(w?.spelling ?? []).filter((x) => x === word).map((x): Line => ["spelling", x]),
  ...(w?.prioritise ?? []).filter((x) => x === word).map((x): Line => ["prioritise", x]),
];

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
