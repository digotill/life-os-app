// The order of cards by when they were used last. Pure, so `npm test` runs it.
export type Used = { id: string; at: number };

/** The order of a page. On a `fresh` visit what was used last stands first. After that nothing changes its place, and only what is new comes on top. */
export function settled(held: string[], now: Used[], fresh: boolean): string[] {
  const known = new Set(fresh ? [] : held);
  const add = now.filter((x) => !known.has(x.id)).sort((a, b) => b.at - a.at).map((x) => x.id);
  return fresh ? add : add.length ? [...add, ...held] : held;
}

/** Notes that something was used, and forgets the oldest ones over `most`. */
export function noted(was: Record<string, number>, id: string, at: number, most = 300): Record<string, number> {
  const { [id]: _, ...rest } = was;
  return Object.fromEntries([...Object.entries(rest).sort((a, b) => b[1] - a[1]).slice(0, most - 1), [id, at]]);
}
