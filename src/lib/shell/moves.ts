// Where the new page comes from in a page change, for every menu mode. Numbers only, so tests/moves.test.mjs can check them.
// `box` is the page's own room: the window, or what is left of it beside the sidebar.
// Beside the sidebar pages move up and down, as the menu lists them: a move to the left would go in under the menu.
// Only transform and opacity where it can be: the browser's compositor plays those, also while the page itself is busy.
import type { Fx } from "$lib/motion";

export type Box = { left: number; top: number; width: number; height: number };
export type At = { side: boolean; back: boolean; box: Box; /** the click or the tab's middle, in the window */ x: number; y: number; /** the tab */ rect?: Box };
export type Move = { frames: Keyframe[]; ms: number; ease: string };

/** The page that leaves fades where it stands, for this many ms: under 80 at Normal. */
export const LEAVE = 56;
/** How far the old page fades while the next one is built, and where that one starts: the window is never empty. */
export const STILL = 0.4;
const OUT = "cubic-bezier(0.23, 1, 0.32, 1)", EASE = "cubic-bezier(0.22, 1, 0.36, 1)";
const px = (n: number) => `${Math.round(n)}px`;
const rest: Keyframe = { opacity: 1, transform: "none" };

export function moveOf(fx: Fx, { side, back, box, x, y, rect }: At): Move {
  const { width: w, height: h } = box, X = x - box.left, Y = y - box.top; // the click, seen from the room's corner
  const span = side ? h : w, on = back ? -1 : 1; // a later page comes from the right, or from below beside the sidebar
  switch (fx) {
    case "area": // the accent spills from the tab (motion.ts) while the page comes in under it
      return { frames: [{ opacity: STILL, transform: "translateY(14px) scale(0.99)" }, rest], ms: 360, ease: EASE };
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
      return { frames: [{ opacity: STILL, transform: "translateY(56px) scale(0.99)" }, rest], ms: 270, ease: OUT };
    case "breath": // Wellbeing
      return { frames: [{ opacity: STILL, transform: "scale(1.02)" }, rest], ms: 230, ease: OUT };
    case "circle": { // Photos: the new page opens in a circle from the click, or from the sidebar's edge beside the tab
      const at = `${px(X)} ${px(Y)}`, r = Math.hypot(Math.max(X, w - X), Math.max(Y, h - Y));
      return { frames: [{ clipPath: `circle(${px(Math.max(0, -X))} at ${at})` }, { clipPath: `circle(${px(r)} at ${at})` }], ms: 320, ease: EASE };
    }
    case "ink": { // Journal: the new page seeps in from the click. The way there is part of the transform: a moving origin would hold up the compositor
      const by = 1.05, to = (at: number, size: number) => `${((1 - by) * (at - size / 2)).toFixed(1)}px`;
      return { frames: [{ opacity: STILL, transform: `translate(${to(X, w)}, ${to(Y, h)}) scale(${by})` }, rest], ms: 300, ease: EASE };
    }
    case "still": // Media: Watch, Read and Games have every part at the same place, so nothing moves, only what stands in it changes
      return { frames: [{ opacity: STILL }, { opacity: 1 }], ms: 200, ease: OUT };
    default: // a name with one page, Settings, and a page inside a page
      return { frames: [{ opacity: STILL, transform: "translateY(6px)" }, rest], ms: 190, ease: OUT };
  }
}
/** A card that grows into its page, or folds back (grow.ts): the page only fades in. */
export const GROW: Move = { frames: [{ opacity: 0 }, { opacity: 1 }], ms: 210, ease: OUT };
