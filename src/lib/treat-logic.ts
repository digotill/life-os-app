// Which of the user's things a treat means. `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { slug } from "./media/cover-logic.ts";

export type Wish = { is: "game" | "watch" | "read" | "shop"; name: string; source?: string; id?: string };

/** The one with this name, else the longest name that stands in the words: "next episode of The Bear". The first list wins, so what is here comes before what is planned. */
export function findWish(all: Wish[], words: string): Wish | undefined {
  const q = slug(words), inside = (w: Wish) => { const s = slug(w.name); return s.length > 2 && `-${q}-`.includes(`-${s}-`); };
  return all.find((w) => slug(w.name) === q) ?? all.filter(inside).reduce<Wish | undefined>((a, b) => (a && a.name.length >= b.name.length ? a : b), undefined);
}
