// A box of clips opens: all that the window shows of it fly out, each a little after the one before, and the rest of the wall comes up
// below them. Folded, they go back in. The number of a spring (unfold.ts) moves them all, so a turn halfway goes on from where it is.
// No Tauri or $lib imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { part, run, type Rect, type Spring, type Way } from "./unfold.ts";

export const MOST = 40; // a window full of small ones. Six of a full window looked like a mistake
// How each one lies in the box: a little up or down, a little turned.
const LIES = [[-8, 3], [-4, -5], [0, 1], [2, 0], [2, 0], [2, 0]] as const;
const HOP = 28; // px up on the way
const IN = 0.82; // of the box one of them takes. It fits in both ways: by the width alone they grew on their way into a wide box
const WIDE = 2.4; // a box this much longer than high has them side by side

/** Tile `i` of `n` that rests at `own`, when the number is `x`: 0 lies in the box, 1 on the wall. */
export function flight(box: Rect, own: Rect, i: number, x: number, n: number = LIES.length): Keyframe {
  const late = 0.25 * (i / Math.max(5, n - 1)), p = part(x, late, 0.75 + late), t = 1 - (1 - p) ** 2, back = 1 - t, [y, turn] = LIES[i % LIES.length];
  const small = Math.min((IN * box.width) / own.width, (IN * box.height) / own.height, 1);
  const aside = box.width < WIDE * box.height ? 0 : (IN * box.width - own.width * small) * ((i % LIES.length) / (LIES.length - 1) - 0.5);
  const dx = box.left + box.width / 2 + aside - own.left - own.width / 2, dy = box.top + box.height / 2 + y - own.top - own.height / 2;
  const s = 1 + (small - 1) * back;
  return { transform: `translate(${(dx * back).toFixed(2)}px, ${(dy * back - HOP * 4 * t * back).toFixed(2)}px) rotate(${(turn * back).toFixed(2)}deg) scale(${s.toFixed(4)})`, opacity: part(t, 0, 0.12) };
}

const frame = () => new Promise((r) => requestAnimationFrame(r));
const pic = (el: Element) => el.querySelector("img");
/** Its picture is there. A drawn cover (art/Paper.svelte) always is. */
export const drawn = (el: Element) => { const i = pic(el); return i ? i.complete && !!i.naturalWidth : !!el.querySelector(".paper"); };
/** Waits for the rows of a new wall and the pictures that fly, a tenth of a second at most. */
export async function built(wall: HTMLElement) {
  for (let i = 0; i < 6 && !wall.querySelector(".row"); i++) await frame();
  const pics = [...wall.querySelectorAll(".jw")].slice(0, MOST).map(pic).filter((x) => !!x);
  await Promise.race([Promise.all(pics.map((x) => x.decode().catch(() => {}))), new Promise((r) => setTimeout(r, 90))]);
}

/** Moves the wall out of `box` or back into it. Only a tile with its picture ready flies. With no box all of it fades in place. */
export function spill(wall: HTMLElement, box: Rect | undefined, s: Spring): Way {
  const rest = (x: number) => ({ opacity: part(x, 0.35, 0.95), transform: `translateY(${((1 - x) * 28).toFixed(2)}px)` });
  const rows = [...wall.querySelectorAll<HTMLElement>(".row")], parts: Parameters<typeof run>[0] = [];
  if (!rows.length) return { spring: s, runs: run([[wall, rest]], s) };
  const all = [...wall.querySelectorAll<HTMLElement>(".jw")].map((el) => ({ el, own: el.getBoundingClientRect() }));
  const flies = !box ? [] : all.filter(({ el, own }) => own.bottom > 0 && own.top < innerHeight && drawn(el)).slice(0, MOST);
  flies.forEach(({ el, own }, i) => parts.push([el, (x) => flight(box!, own, i, x, flies.length)]));
  const fly = new Set(flies.map((f) => f.el));
  for (const r of rows) {
    const own = [...r.children] as HTMLElement[];
    if (own.some((t) => fly.has(t))) for (const t of own) { if (!fly.has(t)) parts.push([t, rest]); }
    else parts.push([r, rest]);
  }
  return { spring: s, runs: run(parts, s) };
}
