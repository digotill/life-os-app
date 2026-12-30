// Photos > Review: the parts of the library to go through and thin out. No Svelte or Tauri imports, so `npm test` runs it.
type File = { path: string; key: string; size: number; live?: { path: string; size: number } };

/** One card on Review. `id` names what it opens: all, size, long, came, nobody, "who:Mum" or "thing:Sea". */
export type Part = { id: string; name: string; says: string; /** the photo on its card */ key?: string };
/** As many as one can go through in a sitting: the ones after them save little. */
export const BIGGEST = 500;
/** A film from here on is a long one, in seconds. */
export const LONG = 60;

/** With the film of a live photo. */
export const sizeOf = (c: File) => c.size + (c.live?.size ?? 0);
export const biggest = <T extends File>(l: readonly T[]) => [...l].sort((a, b) => sizeOf(b) - sizeOf(a)).slice(0, BIGGEST);
export const longest = <T extends File>(l: readonly T[], secs: ReadonlyMap<string, number>) => l.filter((c) => !c.live && (secs.get(c.key) ?? 0) >= LONG).sort((a, b) => secs.get(b.key)! - secs.get(a.key)!);
/** The files of these keys, in the order of the keys. */
export const inOrder = <T extends File>(byKey: ReadonlyMap<string, T>, keys: readonly string[]) => [...new Set(keys)].flatMap((k) => byKey.get(k) ?? []);

/** Where he stopped in each part, by the key of the photo. One that is gone since: from the start. */
export const from = (l: readonly File[], key: string | undefined) => Math.max(0, key ? l.findIndex((c) => c.key === key) : 0);
export function noted(text: string | null): Record<string, string> {
  try { const o: unknown = JSON.parse(text ?? ""); return o && typeof o === "object" && !Array.isArray(o) ? Object.fromEntries(Object.entries(o).filter((e): e is [string, string] => typeof e[1] === "string")) : {}; } catch { return {}; }
}
