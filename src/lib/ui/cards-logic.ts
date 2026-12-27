// Where the cards of a page stand and which are off, as settings.json keeps them: `cards`, one list for each group of cards.
// "|" is where the next column starts, "-" before a name says that the card is off. No imports, so node can test it.

/** `col`: the column it stands in first. */
export type Card = { id: string; label: string; col?: number };
export type Slot = { id: string; off: boolean };

/** The columns as they were left. A name that no card has is dropped, a card that is new stands last in its own column. */
export function columnsOf(saved: string[] | undefined, cards: Card[], n = 1): Slot[][] {
  const out: Slot[][] = Array.from({ length: n }, () => []), left = new Set(cards.map((c) => c.id));
  let at = 0;
  for (const w of saved ?? []) {
    if (w === "|") { at = Math.min(n - 1, at + 1); continue; }
    const off = w.startsWith("-"), id = off ? w.slice(1) : w;
    if (left.delete(id)) out[at].push({ id, off });
  }
  for (const c of cards) if (left.has(c.id)) out[Math.min(n - 1, c.col ?? 0)].push({ id: c.id, off: false });
  return out;
}
export const wordsOf = (cols: Slot[][]): string[] => cols.flatMap((c, i) => [...(i ? ["|"] : []), ...c.map((s) => (s.off ? `-${s.id}` : s.id))]);

/** The card goes before `next`, or to the end of the column without one. */
export function put(cols: Slot[][], id: string, col: number, next?: string): Slot[][] {
  const it = cols.flat().find((s) => s.id === id);
  if (!it || next === id || !cols[col]) return cols;
  const out = cols.map((c) => c.filter((s) => s.id !== id)), at = out[col].findIndex((s) => s.id === next);
  out[col].splice(at < 0 ? out[col].length : at, 0, it);
  return out;
}
/** One step with an arrow key: along its column, or over to the one beside it at about the same height. */
export function step(cols: Slot[][], id: string, key: string): Slot[][] {
  const col = cols.findIndex((c) => c.some((s) => s.id === id)), at = cols[col]?.findIndex((s) => s.id === id), by = { ArrowUp: -1, ArrowLeft: -1, ArrowDown: 1, ArrowRight: 1 }[key];
  if (col < 0 || !by) return cols;
  if (cols.length > 1 && /Left|Right/.test(key)) return put(cols, id, col + by, cols[col + by]?.[at]?.id);
  const to = at + by;
  return to < 0 || to >= cols[col].length ? cols : put(cols, id, col, cols[col][by < 0 ? to : to + 1]?.id);
}
export const turn = (cols: Slot[][], id: string): Slot[][] => cols.map((c) => c.map((s) => (s.id === id ? { ...s, off: !s.off } : s)));

/** settings.json `cards`. Before it, Overview had an order and a list of hidden ones for two of its cards. */
export function cardsOf(s: Record<string, unknown>): Record<string, string[]> {
  const words = (v: unknown) => (Array.isArray(v) ? v.filter((x): x is string => typeof x === "string") : []);
  const all = Object.fromEntries(Object.entries(s.cards && typeof s.cards === "object" ? s.cards : {}).filter(([, v]) => Array.isArray(v)).map(([k, v]) => [k, words(v)]));
  const order = words(s.today_order), off = words(s.today_hidden);
  if (!all.overview && order.length + off.length) all.overview = ["now", "things", "|", "did", ...new Set([...order, "habits", "countdown"])].map((id) => (off.includes(id) ? `-${id}` : id));
  return all;
}
