// Where the new page comes from in a page change, for every menu mode. Numbers only, so tests/moves.test.mjs can check them.
// `box` is the page's own room: the window, or what is left of it beside the sidebar.
// Beside the sidebar pages move up and down, as the menu lists them: a move to the left would go in under the menu.
// No page comes in a hair smaller: the browser draws it once at that size and once more at its own, a stop of 117 ms on the way into Media.
// Only transform and opacity where it can be: the browser's compositor plays those, also while the page itself is busy.
import type { Fx } from "$lib/motion";

export type Box = { left: number; top: number; width: number; height: number };
export type At = { side: boolean; back: boolean; box: Box; /** the click or the tab's middle, in the window */ x: number; y: number; /** the tab */ rect?: Box };
export type Move = { frames: Keyframe[]; ms: number; ease: string };

/** The page that leaves fades for this many ms: under 80 at Normal. It drifts a little on (leaveOf), so there is motion from the press on. */
export const LEAVE = 56;
/** How far the old page fades while the next one is built, and where that one starts: the window is never empty. */
export const STILL = 0.4;
const OUT = "cubic-bezier(0.23, 1, 0.32, 1)", EASE = "cubic-bezier(0.22, 1, 0.36, 1)";
const px = (n: number) => `${Math.round(n)}px`;
const rest: Keyframe = { opacity: 1, transform: "none" };

/** A circle as a box with round corners: the graphics chip cuts that by itself, and circle() is painted anew as a mask in every picture. */
export const roundCut = (x: number, y: number, r: number, w: number, h: number) => `inset(${px(y - r)} ${px(w - x - r)} ${px(h - y - r)} ${px(x - r)} round ${px(r)})`;

export function moveOf(fx: Fx, { side, back, box, x, y, rect }: At): Move {
  const { width: w, height: h } = box, X = x - box.left, Y = y - box.top; // the click, seen from the room's corner
  const span = side ? h : w, on = back ? -1 : 1; // a later page comes from the right, or from below beside the sidebar
  switch (fx) {
    case "area": // the accent spills from the tab (motion.ts) as the page comes in under it
      return { frames: [{ opacity: STILL, transform: "translateY(14px)" }, rest], ms: 360, ease: EASE };
    case "slide": { // Calendar, PC: the pages lie along in order. A tenth of the way, at most 140 px in a wide window
      const step = px(on * Math.min(span * 0.1, 140));
      return { frames: [{ opacity: STILL, transform: side ? `translateY(${step})` : `translateX(${step})` }, rest], ms: 250, ease: OUT };
    }
    case "morph": { // Overview: the tab grows into the page. A tab in the sidebar lies outside the room: the page unrolls from the edge beside it
      const t = rect ?? { left: x, top: y, width: 0, height: 0 };
      const inset = [t.top - box.top, box.left + w - t.left - t.width, box.top + h - t.top - t.height, t.left - box.left].map((n, i) => px(Math.max(0, Math.min(n, i % 2 ? w : h))));
      return { frames: [{ clipPath: `inset(${inset.join(" ")} round 999px)`, backgroundColor: "var(--accent-tint)" }, { clipPath: "inset(0px 0px 0px 0px round 0px)", backgroundColor: "transparent" }], ms: 300, ease: EASE };
    }
    case "stack": // Plan: the new page is dealt on top from below
      return { frames: [{ opacity: STILL, transform: "translateY(56px)" }, rest], ms: 270, ease: OUT };
    case "breath": // Wellbeing
      return { frames: [{ opacity: STILL, transform: "scale(1.02)" }, rest], ms: 230, ease: OUT };
    case "circle": { // Photos: the new page opens in a circle from the click, or from the sidebar's edge beside the tab
      return { frames: [{ clipPath: roundCut(X, Y, Math.max(0, -X), w, h) }, { clipPath: roundCut(X, Y, Math.hypot(Math.max(X, w - X), Math.max(Y, h - Y)), w, h) }], ms: 320, ease: EASE };
    }
    case "still": // Media: Watch, Read and Games have every part at the same place, so nothing moves, only what stands in it changes
      return { frames: [{ opacity: STILL }, { opacity: 1 }], ms: 200, ease: OUT };
    default: // a name with one page, Settings, and a page inside a page
      return { frames: [{ opacity: STILL, transform: "translateY(6px)" }, rest], ms: 190, ease: OUT };
  }
}
/** How long the old page drifts while the next one is built. The compositor plays it, so it goes on while the page itself is busy. */
export const DRIFT = 240;
/** The way of the old page: a little against the one that comes. Parts that stand at the same place on both pages do not move. */
export function leaveOf(fx: Fx, { side, back }: { side: boolean; back: boolean }): string {
  const on = back ? 1 : -1;
  if (fx === "still") return "none";
  if (fx === "slide") return side ? `translateY(${on * 24}px)` : `translateX(${on * 24}px)`;
  return "translateY(-8px)";
}
/** A card that grows into its page, or folds back (grow.ts): the page only fades in. */
export const GROW: Move = { frames: [{ opacity: 0 }, { opacity: 1 }], ms: 210, ease: OUT };
