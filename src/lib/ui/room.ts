// What opens at a button finds its own place. Its CSS says where it wants to be: `top: calc(100% + 8px)` for under the button or `bottom: ...` for
// over it, with `left` or `right`. `use:room` turns it round when the window ends there and the other side has more room, moves it sideways into
// the window, and lets it scroll inside when it is taller than both. In a half of the split view the half counts as the window.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { lidOf } from "../shell/half-place.ts";

const EDGE = 8;

/** Where it goes, in px of the window. `at`: from where to where the button stands. `gap`: how far the panel is from it. */
export function fits({ at, gap, high, lid, foot, up }: { at: { top: number; bottom: number }; gap: number; high: number; lid: number; foot: number; up: boolean }): { up: boolean; most: number } {
  const over = at.top - gap - lid, under = foot - at.bottom - gap, own = up ? over : under, other = up ? under : over;
  const turn = high > own && other > own;
  return { up: up !== turn, most: Math.max(0, Math.floor(turn ? other : own)) };
}
/** How far it moves sideways to stand inside, its left side first. */
export const aside = (left: number, wide: number, room: number) => Math.max(EDGE, Math.min(left, room - wide - EDGE)) - left;

export function room(node: HTMLElement) {
  const own = getComputedStyle(node), home = node.offsetParent;
  if (own.position !== "absolute" || !home) return; // on a phone it can be a sheet, placed by its CSS
  const up = node.offsetTop < 0, gap = up ? -node.offsetTop - node.offsetHeight : node.offsetTop - home.clientHeight;
  const bar = parseFloat(own.getPropertyValue("--top")), x = own.transformOrigin.split(" ")[0];
  const cap = parseFloat(own.maxHeight) || Infinity, move = own.translate.split(" ")[0]; // "-50%" for what stands over the middle of its button
  let side: boolean | undefined; // it stays on its side while its content comes in

  const set = () => {
    const read = node.scrollTop;
    node.style.maxHeight = node.style.overflowY = "";
    const r = home.getBoundingClientRect(), wide = node.offsetWidth, high = node.offsetHeight;
    const lid = Math.max(lidOf(node), bar ? bar - EDGE : 0); // under the tabs, not over them
    const to = fits({ at: r, gap, high, lid, foot: innerHeight - EDGE, up: side ?? up });
    if (side === undefined) side = to.up;
    else if (to.up !== side) Object.assign(to, fits({ at: r, gap, high: 0, lid, foot: innerHeight - EDGE, up: side }));
    Object.assign(node.style, { top: side ? "auto" : `calc(100% + ${gap}px)`, bottom: side ? `calc(100% + ${gap}px)` : "auto" });
    if (high > to.most) Object.assign(node.style, { maxHeight: `${Math.min(cap, to.most)}px`, overflowY: "auto" });
    node.scrollTop = read;
    const mine = (parseFloat(move) || 0) * (move.endsWith("%") ? wide / 100 : 1), by = aside(r.left + node.offsetLeft + mine, wide, innerWidth);
    node.style.translate = by ? `${mine + by}px 0` : "";
    node.style.transformOrigin = `${parseFloat(x) - by}px ${side ? "100%" : "0"}`;
  };
  const again = () => { side = undefined; set(); };
  set();
  const ro = new ResizeObserver(set);
  ro.observe(node);
  addEventListener("resize", again);
  return { destroy() { ro.disconnect(); removeEventListener("resize", again); } };
}
