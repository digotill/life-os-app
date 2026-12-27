// What was typed in an event card that closed without Save or Cancel (tests/kept.test.mjs).
// An old event's changes wait for that event, a new event's words for the next new card.
// Each new card has its own words: a second one opened over the first starts empty and drops only its own.

export function keeper<T>() {
  const old = new Map<string, T>();
  let fresh: { words?: T; open: boolean }[] = [];
  /** One card. `id` is null for a new event. */
  return (id: string | null) => {
    if (id !== null) return { get: () => old.get(id), set: (w?: T) => void (w ? old.set(id, w) : old.delete(id)), close() {} };
    const mine = fresh.findLast((x) => !x.open) ?? { open: true };
    mine.open = true;
    const list = () => { fresh = fresh.filter((x) => x !== mine); if (mine.open || mine.words) fresh.push(mine); };
    list();
    return { get: () => mine.words, set(w?: T) { mine.words = w; list(); }, close() { mine.open = false; list(); } };
  };
}
