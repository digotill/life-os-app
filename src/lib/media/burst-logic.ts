// Shots of one moment stand as one tile on the wall of Photos, with their number. src-tauri/src/doubles finds them. No Svelte or Tauri imports, so `npm test` runs it.

/** What a tile stands for: the name of its moment, how many shots, and whether they all show now. */
export type Burst = { id: string; n: number; open: boolean; /** the other shots */ rest: string[] };
type Shot = { key: string; path: string };

/** The moment of each photo, by its key. A photo in two of them belongs to the first. */
export function momentsOf(lists: string[][]): Map<string, string> {
  const of = new Map<string, string>();
  for (const l of lists) for (const k of l) if (!of.has(k)) of.set(k, l[0]);
  return of;
}

/** One group of the wall with each moment in one tile, in the place of its first shot. The shots of an open one stand side by side there.
    `all`: every shot in that order, for the large view. */
export function fold<T extends Shot>(list: T[], of: Map<string, string>, open: Set<string>): { items: T[]; all: T[]; tiles: Map<string, Burst> } {
  const shots = new Map<string, T[]>(), tiles = new Map<string, Burst>();
  for (const c of list) { const id = of.get(c.key); if (id) { const l = shots.get(id); if (l) l.push(c); else shots.set(id, [c]); } }
  for (const [id, l] of shots) if (l.length > 1) tiles.set(l[0].path, { id, n: l.length, open: open.has(id), rest: l.slice(1).map((c) => c.path) });
  if (!tiles.size) return { items: list, all: list, tiles };
  const items: T[] = [], all: T[] = [];
  for (const c of list) {
    const id = of.get(c.key) ?? "", l = shots.get(id);
    if (!l || l.length < 2) { items.push(c); all.push(c); }
    else if (c === l[0]) { all.push(...l); items.push(...(open.has(id) ? l : [c])); }
  }
  return { items, all, tiles };
}
