// Nothing is drawn while a new page moves in. What comes in that time waits until the page stands, and the skeleton stands in its place.
// What comes before the page moves is not held: it is there in its first frame. Nor is what comes as the move begins: files of this
// laptop answer that fast, and to hold them would leave a skeleton for half a second more.
let moving: Promise<unknown> | undefined;
let began = 0;
const EARLY = 200; // ms from the start of a move
const MOST = 1000; // ms. The clock of a move stands still in a window that is not seen

/** For motion.ts: a page moves from now until `ends`. */
export function moves(ends: Promise<unknown>) {
  moving = ends;
  began = performance.now();
  ends.then(() => { if (moving === ends) moving = undefined; });
}
/** `answer`, or its error, as soon as no page moves. */
export async function calm<T>(answer: Promise<T>): Promise<T> {
  try { return await answer; }
  finally { if (moving && performance.now() - began > EARLY) await Promise.race([moving, new Promise((r) => setTimeout(r, MOST))]); }
}
