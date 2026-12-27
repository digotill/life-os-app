// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fold } from "../search-text.ts";

/** What a Combo lists for the typed text: all of it for none, else names that start with it, then names that hold it. */
export function comboMatches(options: readonly string[], typed: string): string[] {
  const q = fold(typed.trim());
  if (!q) return [...options];
  const starts = options.filter((o) => fold(o).startsWith(q));
  return [...starts, ...options.filter((o) => !starts.includes(o) && fold(o).includes(q))];
}
