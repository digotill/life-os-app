// Which pages stay behind the one that shows (keep.svelte.ts). No screen in here, so tests/keep.test.mjs can ask it.

/** `seen`: the greater, the later it was looked at. */
export type Page = { id: string; seen: number };
type Rules<T> = {
  /** How many may wait behind the one that shows. */
  most: number;
  /** A page behind the PIN: never kept. */
  shut: (page: T) => boolean;
  /** It holds typed words that no button has saved: it goes last. */
  words: (page: T) => boolean;
};

/** This page shows that address, such as Photos and its Albums: `/photos/[[view=albums]]`. */
export const isOf = (id: string, path: string) => new RegExp(`^${id.replace(/\/\[\[.*?\]\]|\[.*?\]/g, (p) => (p[0] === "/" ? "(/[^/]+)?" : "[^/]+"))}$`).test(path);

/** The pages after `id` was opened. Their order stays, so nothing in the window moves. The same list comes back when nothing changed. */
export function turnTo<T extends Page>(pages: T[], id: string, make: () => T, { most, shut, words }: Rules<T>): T[] {
  const now = pages.find((p) => p.id === id) ?? make();
  now.seen = 1 + Math.max(0, ...pages.map((p) => p.seen));
  const behind = pages.filter((p) => p !== now);
  let stay = behind.filter((p) => !shut(p));
  if (stay.length > most) {
    const goes = [...stay].sort((a, b) => +words(a) - +words(b) || a.seen - b.seen).slice(0, stay.length - most);
    stay = stay.filter((p) => !goes.includes(p));
  }
  if (stay.length === behind.length && pages.includes(now)) return pages;
  return [...pages.filter((p) => p === now || stay.includes(p)), ...(pages.includes(now) ? [] : [now])];
}
