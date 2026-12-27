// How the Plan page moves: what stands under a change of height glides to its new place, and a new or moved line
// flies to its row. A list folds with the shared Unfold.svelte. Only transform and opacity move, on top of any move that still
// runs, so a new press always starts from what is on screen.
import { overPage } from "$lib/shell/half-place";

const EASE = "cubic-bezier(0.23, 1, 0.32, 1)"; // --ease-out
const inView = (top: number, bottom: number) => bottom > -100 && top < innerHeight + 100;

export type Tops = Map<HTMLElement, number>;
/** Where every card, and every row inside its card, is seen now. */
export function tops(root: HTMLElement | undefined): Tops {
  const out: Tops = new Map(), cards = new Map<Element, number>(); // a card is measured once, not for each of its rows
  for (const n of root?.querySelectorAll<HTMLElement>("[data-glide]") ?? []) {
    const card = n.parentElement?.closest("[data-glide]"), top = n.getBoundingClientRect().top;
    if (card) out.set(n, top - cards.get(card)!); else { cards.set(n, top); out.set(n, top); }
  }
  return out;
}
const runs = new WeakMap<HTMLElement, Animation>();
/** After a change: what stands elsewhere now glides there from where it was seen. */
export function glide(root: HTMLElement | undefined, was: Tops) {
  if (!was.size) return; // a page that has just come: asking where things stand would lay it out in the middle of its build
  for (const n of was.keys()) { runs.get(n)?.cancel(); runs.delete(n); } // `was` has them in it already
  for (const [n, top] of tops(root)) {
    const d = (was.get(n) ?? top) - top;
    if (Math.abs(d) < 1) continue;
    const r = n.getBoundingClientRect();
    if (!(inView(r.top, r.bottom) || inView(r.top + d, r.bottom + d))) continue;
    runs.set(n, n.animate({ transform: [`translateY(${d}px)`, "translateY(0px)"] }, { duration: 240, easing: EASE })); // no `composite`: the graphics chip can play it
  }
}

// ---- Springs ----

const made = new Map<string, { duration: number; easing: string }>();
/** A spring as an easing. `k` is how stiff it is, `z` how calm: under 1 it goes a little past its place and comes back. */
export function spring(k: number, z: number) {
  let s = made.get(`${k} ${z}`);
  if (!s) {
    const w = Math.sqrt(k), d = w * Math.sqrt(Math.max(1e-6, 1 - z * z)), end = 6.2 / (z * w), n = Math.ceil(end * 60);
    const left = (t: number) => Math.exp(-z * w * t) * (Math.cos(d * t) + ((z * w) / d) * Math.sin(d * t));
    made.set(`${k} ${z}`, (s = { duration: end * 1000, easing: `linear(${Array.from({ length: n + 1 }, (_, i) => (i === n ? 1 : 1 - left((i / n) * end)).toFixed(4)).join()})` }));
  }
  return s;
}

/** Where a line that comes into a list was before: its words in the field, or its row in another list. */
export type From = { box: DOMRect; as: "words" | "row" };

/** `in:arrive`: typed words fly in from the field, a moved row lands from where it was, any other row comes up a little. */
export function arrive(row: HTMLElement, { from, still }: { from: () => From | null; still: boolean }) {
  const was = from();
  if (still) return { duration: 0 };
  if (!was) return { duration: 200, css: (t: number) => `opacity: ${t}; transform: translateY(${(1 - t) * 6}px)` };
  const words = was.as === "words", part = (words && row.querySelector<HTMLElement>(".name")) || row, to = part.getBoundingClientRect();
  const x = was.box.left - to.left, y = was.box.top + was.box.height / 2 - to.top - Math.min(to.height, 44) / 2;
  const add = (from: string, to: string, s: ReturnType<typeof spring>) => part.animate({ transform: [from, to] }, { ...s, composite: "add" });
  add(`translateX(${x}px)`, "translateX(0)", words ? spring(420, 0.9) : spring(300, 0.84));
  add(`translateY(${y}px)`, "translateY(0)", words ? spring(300, 0.86) : spring(300, 0.84));
  if (words) row.querySelector(".tick")?.animate({ scale: [0.4, 1] }, { ...spring(700, 0.6), delay: 130, fill: "backwards" });
  else add("scale(1.03)", "scale(1)", spring(300, 0.84));
  return { duration: 0 };
}

/** The words of a line whose row is not in view: they go to the nearest edge of the page, or into the head of a shut list. */
export function sendOff(words: string, from: From, to: Element | null | undefined) {
  const b = to?.getBoundingClientRect(), n = document.createElement("span");
  n.setAttribute("aria-hidden", "true");
  n.textContent = words;
  n.style.cssText = `position:fixed;z-index:60;left:${from.box.left}px;top:${from.box.top}px;max-width:360px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;pointer-events:none`;
  overPage().append(n);
  const y = Math.min(innerHeight + 20, Math.max(-40, b?.top ?? innerHeight)) - from.box.top, x = (b?.left ?? from.box.left) + 38 - from.box.left;
  n.animate([{ transform: "none", opacity: 1 }, { opacity: 0.9, offset: 0.6 }, { transform: `translate(${x}px, ${y}px) scale(0.9)`, opacity: 0 }], { ...spring(300, 0.95), fill: "both" }).onfinish = () => n.remove();
}
