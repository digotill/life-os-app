// The sums behind glides.ts. No DOM, so node can test it.
export type Box = { top: number; left: number; width: number; height: number };

/** From here on a move does not glide: nobody follows it with the eye, and on its way it would run over all that stands there. */
export const FAR = 240;
/** A part taller than this is a view and no line. */
export const VIEW = 160;
export type Step = { x: number; y: number };

/** Large enough to be followed with the eye all the way to another column. */
export const isCard = (b: Box) => b.height > VIEW / 2 && b.width > VIEW;

/** How far from its new place a part was. "far": it does not glide, it fades in where it stands now. Null when nobody has to see it: it
    is hidden, is out of view both times, or went sideways as well. `other`: it stands in another box now, such as a card that changed its
    column. That one glides both ways, however far: it is one thing, and the eye looks for it. */
export function shift(was: Box, now: Box, view: number, other = false): Step | "far" | null {
  const x = was.left - now.left, y = was.top - now.top, inView = (b: Box) => b.top < view && b.top + b.height > 0;
  if (!now.height || !was.height || !(inView(was) || inView(now))) return null;
  if (Math.abs(x) > 2) return other && isCard({ ...was, width: now.width }) && inView(was) ? { x, y } : null;
  return Math.abs(y) < 1 ? { x: 0, y: 0 } : Math.abs(y) > FAR ? "far" : { x: 0, y };
}

/** One box round all of them. */
export function around(l: Box[]): Box {
  const top = Math.min(...l.map((b) => b.top)), left = Math.min(...l.map((b) => b.left));
  return { top, left, width: Math.max(...l.map((b) => b.left + b.width)) - left, height: Math.max(...l.map((b) => b.top + b.height)) - top };
}
/** One of them covers more than this share of the other. */
export function covers(a: Box, b: Box, share = 1 / 3): boolean {
  const w = Math.min(a.left + a.width, b.left + b.width) - Math.max(a.left, b.left), h = Math.min(a.top + a.height, b.top + b.height) - Math.max(a.top, b.top);
  return w > 0 && h > 0 && w * h > Math.min(a.width * a.height, b.width * b.height) * share;
}
/** What left and what came in its place are two views, not two lines. */
export const views = (left: Box, came: Box) => left.height > VIEW && came.height > VIEW && covers(left, came);

const words = (s: string) => new Set(s.toLowerCase().match(/\p{L}+|\d+/gu));
/** Two texts share most of their words: the same thing written anew, such as a card with one more tick. */
export function alike(a: string, b: string): boolean {
  const x = words(a), y = words(b);
  return [...x].filter((w) => y.has(w)).length * 2 >= (x.size + y.size) * 0.7;
}

export type Part<E> = { e: E; box: Box; tag: string; text: string };
const spot = (a: Box, b: Box) => Math.abs(a.top - b.top) < 3 && Math.abs(a.left - b.left) < 3 && Math.abs(a.height - b.height) < 12;
function pairs<E>(left: Part<E>[], came: Part<E>[], fits: (a: Part<E>, b: Part<E>) => boolean): [E, E][] {
  const out: [E, E][] = [], free = new Set(came);
  for (const a of left) { const b = [...free].find((b) => b.tag === a.tag && fits(a, b)); if (b) { free.delete(b); out.push([a.e, b.e]); } }
  return out;
}
/** Which part that came is one that left, written anew. Each is taken once. First by its words, wherever it stands. */
export const byWords = <E>(left: Part<E>[], came: Part<E>[]) => pairs(left, came, (a, b) => !!a.text.trim() && b.text === a.text);
/** Then by its place: a line whose words changed. */
export const byPlace = <E>(left: Part<E>[], came: Part<E>[]) => pairs(left, came, (a, b) => spot(a.box, b.box));
/** All of it stands where it stood and says nearly the same: no other view, however tall it is. */
export const anew = <E>(left: Part<E>[], came: Part<E>[]) => left.length === came.length && byPlace(left, came).length === left.length && alike(left.map((p) => p.text).join(" "), came.map((p) => p.text).join(" "));

/** A press leads to `to` on the same page. More than one window away the way there cannot be read, so it starts this close to the goal. */
const NEAR = 120;
export const startOf = (now: number, to: number, high: number) => (Math.abs(to - now) > high ? to - Math.sign(to - now) * NEAR : now);
