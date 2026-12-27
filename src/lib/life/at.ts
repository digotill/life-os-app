// `@Mum` in a note, a to-do or the journal. No Tauri or $lib imports, so tests/at.test.mjs runs it.
// The text stays plain. Here is only what the list offers while a name is typed.
const low = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

/** The name that is being typed: where its `@` stands, and the letters after it up to the caret. */
export function typedAt(before: string): { at: number; q: string } | null {
  const m = /(?:^|[^\p{L}\p{N}@./\\_+=`-])@([^@\n]{0,40})$/u.exec(before);
  return m && { at: before.length - m[1].length - 1, q: m[1] };
}

/** Who the letters can mean, 8 at most: first the names that start with them, then those with a later word that does.
    `whole`: they are a name already, so Enter belongs to the page again. */
export function whoFits(names: string[], q: string): { names: string[]; whole: boolean } {
  const w = low(q), whole = names.some((n) => low(n) === w.trim());
  const at = (n: string) => ` ${low(n)}`.indexOf(` ${w}`);
  const fit = /^\s/.test(q) ? [] : names.filter((n) => at(n) >= 0 && low(n) !== w.trim());
  return { names: [...fit.filter((n) => at(n) === 0), ...fit.filter((n) => at(n) > 0)].slice(0, 8), whole };
}
