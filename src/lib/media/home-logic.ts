// What Media > Home puts on top. No Tauri or $lib imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { resumeIndex, type Prog } from "./lib-logic.ts";
// @ts-ignore the same
import { beganAt } from "./said-logic.ts";

type File = { rel: string; kind: string; bad?: string };
export type Title<E extends File = File> = { name: string; kind: string; items: E[] };
/** A file that can be opened here. */
export const opens = (e: File) => !e.bad && e.kind !== "cbr";

/** The titles he began and has not finished, the last one opened first, each with the file that goes on. `seen` ones are finished. */
export function begunNow<T extends Title>(titles: T[], prog: Record<string, Prog>, seen: (name: string) => boolean = () => false): { title: T; at: number }[] {
  const order = new Map(Object.keys(prog).map((rel, i) => [rel, i]));
  return titles.flatMap((title) => {
    const from = beganAt(title.kind), when = Math.max(-1, ...title.items.map((e) => (prog[e.rel]?.done || (prog[e.rel]?.pos ?? 0) >= from ? order.get(e.rel)! : -1)));
    if (when < 0 || (title.items.length === 1 && seen(title.name)) || !title.items.some((e) => !prog[e.rel]?.done && opens(e))) return [];
    return [{ title, at: resumeIndex(title.items, prog, from, opens), when }];
  }).sort((a, b) => b.when - a.when).map(({ title, at }) => ({ title, at }));
}

/** One line of both, `max` long: a game and a title in turn, each in its own order. Nobody writes down when a film was opened, only in which
    order, so the game stands first only when it was played today or yesterday. */
export function inTurn<A, B extends { last: string }>(titles: A[], games: B[], today: Date, max = 5): (A | B)[] {
  const day = new Date(today.getFullYear(), today.getMonth(), today.getDate() - 1, 12), since = `${day.getFullYear()}-${String(day.getMonth() + 1).padStart(2, "0")}-${String(day.getDate()).padStart(2, "0")}`;
  const [a, b]: (A | B)[][] = games[0]?.last >= since ? [games, titles] : [titles, games], out: (A | B)[] = [];
  for (let i = 0; i < Math.max(a.length, b.length); i++) out.push(...a.slice(i, i + 1), ...b.slice(i, i + 1));
  return out.slice(0, max);
}
