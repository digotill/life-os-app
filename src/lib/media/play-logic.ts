// The order in which your own songs play, and which player stands in the banner. Pure, so `npm test` runs it.

export type Repeat = "off" | "all" | "one";
/** A player as `music_now` tells it. `pos` and `len` in seconds; `pos` was true at `at` (ms). `len` 0: it does not say. */
export type Player = {
  id: string; app: string; title: string; artist: string; album: string; cover: string;
  playing: boolean; pos: number; len: number; at: number; rate: number; can: { play: boolean; pause: boolean; next: boolean; prev: boolean };
};

/** The places 0 to n-1 in the order they play. Shuffled, the song that was pressed is the first one. */
export function orderOf(n: number, shuffle: boolean, first = 0, rand = Math.random): number[] {
  const all = Array.from({ length: n }, (_, i) => i);
  if (!shuffle || n < 2) return all;
  for (let i = n - 1; i > 0; i--) { const k = Math.floor(rand() * (i + 1)); [all[i], all[k]] = [all[k], all[i]]; }
  const at = all.indexOf(first);
  if (at > 0) [all[0], all[at]] = [all[at], all[0]];
  return all;
}
/**
 * The order with the songs that were put in by hand: `now` plays, `wait` comes right after it, then the list goes on after its own song `last`.
 * `now` is another one than `last` when a song that was put in plays. What was put in and has played is no longer there.
 */
export function orderWith(n: number, shuffle: boolean, last: number, now: number, wait: number[], rand = Math.random): { order: number[]; at: number } {
  const all = orderOf(n, shuffle, last, rand), k = all.indexOf(last) + 1, put = now === last ? [] : [now];
  return { order: [...all.slice(0, k), ...put, ...wait, ...all.slice(k)], at: k - 1 + put.length };
}
/** What was played last stands first, each once, and only so many. */
export const lately = (was: string[], id: string, most = 12): string[] => [id, ...was.filter((x) => x !== id)].slice(0, most);
/** The next place in an order of n, -1 at its end. A press on Next leaves a song that repeats. */
export function nextOf(n: number, at: number, repeat: Repeat, pressed = false): number {
  if (!n) return -1;
  if (repeat === "one" && !pressed) return at;
  return at + 1 < n ? at + 1 : repeat === "off" ? -1 : 0;
}
/** The place before it. The first song begins again, or the last one comes when the list repeats. */
export const prevOf = (n: number, at: number, repeat: Repeat): number => (at > 0 ? at - 1 : repeat === "off" ? 0 : Math.max(0, n - 1));

/** Where a song is now, counted on from what its player said last. */
export function placeNow(p: Pick<Player, "playing" | "pos" | "len" | "at" | "rate">, now: number): number {
  const on = p.playing && p.at ? Math.max(0, now - p.at) / 1000 * (p.rate || 1) : 0;
  return Math.max(0, p.len ? Math.min(p.len, p.pos + on) : p.pos + on);
}

/** Our own sound beside the players of this PC: the ones that play come first, ours before another. */
export function inTurn(own: Player | undefined, others: Player[]): Player[] {
  const all = own ? [own, ...others] : others;
  return [...all.filter((p) => p.playing), ...all.filter((p) => !p.playing)];
}
/** Are the picture and its colours both known? `undefined` is not yet, "" is none. Until then the ones before stay. */
export const lookReady = (cover: string, pic: string | undefined, tint: string | undefined) => !cover || pic === "" || (!!pic && tint !== undefined);
/** Does a player begin that did not play before? Then the banner turns to it, whatever was chosen. */
export const begins = (was: Player[], now: Player[]) => now.some((p) => p.playing && !was.find((w) => w.id === p.id)?.playing);
/** The names for the choice of the player. Two windows of one program are told apart by their song. */
export const namesOf = (list: Player[]) => list.map((p) => ({ value: p.id, label: list.some((o) => o !== p && o.app === p.app) && p.title ? `${p.app}: ${p.title}` : p.app }));
/** "Ana Maré, from Low Tide" */
export const byLine = (p: Pick<Player, "artist" | "album" | "title">) => [p.artist, p.album && p.album !== p.title ? (p.artist ? `from ${p.album}` : p.album) : ""].filter(Boolean).join(", ");
