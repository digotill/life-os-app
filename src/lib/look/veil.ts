// Glass that comes or goes pale. A pane sees nothing behind it as soon as a part around it is half clear or cut, and its blur would blink.
// So over a picture what fades or is cut is each pane by itself, with the blur on the pane (`data-veil` in look.css), never what holds panes.
// A pane that glides needs it too: with a transform the layer under it comes to lie over its own ground, and its edge goes.
const GLASS = ".card, .stat, .pane";

/** What to fade or cut in place of `e`: `e` itself, or when panes stand in it, they and what stands beside them. */
export function pieces(e: HTMLElement): HTMLElement[] {
  if (document.documentElement.dataset.bg !== "pic" || e.matches(GLASS) || !e.querySelector(GLASS) || e.parentElement?.closest(".card, .stat, .pane, .float")) return [e];
  return [...e.children].filter((c) => c instanceof HTMLElement).flatMap(pieces);
}
/** The blur goes from the layer under a pane onto the pane, or back. */
export const veil = (e: HTMLElement, on: boolean) => { if (!on) delete e.dataset.veil; else if (e.matches(GLASS)) e.dataset.veil = ""; };
