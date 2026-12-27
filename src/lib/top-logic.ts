// The Top 3 list of a day, without the page (tests/top-logic.test.mjs).
type Line = { text: string; done: boolean };

/** A list read again keeps the ids of unchanged lines, so an open edit survives. Each id once, as two lines can match. */
export function keepIds<T extends Line & { id: number }>(old: T[], fresh: Line[], nextId: () => number) {
  const left = [...old];
  return fresh.map((t) => {
    const o = left.findIndex((x) => x.text === t.text);
    return { ...t, id: o < 0 ? nextId() : left.splice(o, 1)[0].id };
  });
}

/** Puts a removed line back in its place, or at the end if the list is shorter now. */
export const putIn = (top: Line[], at: number, { text, done }: Line) => [...top.slice(0, at), { text, done }, ...top.slice(at)];
