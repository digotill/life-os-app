// When Focus starts or stops, the small clock takes the place of the words "Life OS" or gives it back, and the names of the top bar make
// room for it: each one glides to its new place, and what comes back fades in. In the sidebar nothing moves then. When a name is hidden or
// shown again, the others make room for it in the same way, in the top bar and in the sidebar. The clock itself flies
// (routes/plan/focus/flight.ts).
const EASE = "cubic-bezier(0.23, 1, 0.32, 1)";
const PARTS = ".brand, .brand > .name, .areas > .tab-at, .rail > .tab";
const on = new WeakMap<Element, Animation>(); // on their way, so a second press goes on from where they are seen

/** Notes where the names are seen now. Call what it gives once the menu has changed: `place` puts the pill under its name first. */
export function makesRoom(bar: HTMLElement) {
  const parts = () => [...bar.querySelectorAll<HTMLElement>(PARTS)], was = new Map(parts().map((e) => [e, e.getBoundingClientRect()]));
  return (place: () => void) => {
    const all = parts();
    for (const e of all) on.get(e)?.cancel();
    place();
    const go = (e: Element, way: Keyframe[]) => { on.get(e)?.cancel(); on.set(e, e.animate(way, { duration: 240, easing: EASE })); };
    for (const [e, b] of all.map((e) => [e, e.getBoundingClientRect()] as const)) { // all are measured first, then all move
      const a = was.get(e), x = (a?.left ?? 0) - b.left, y = (a?.top ?? 0) - b.top;
      if (!b.width) continue;
      if (!a?.width) { e.animate({ opacity: [0, 1] }, { duration: 160, delay: 60, fill: "backwards" }); continue; } // the names have left its place by then
      if (Math.hypot(x, y) < 0.5) continue;
      const way = [{ transform: `translate(${x}px, ${y}px)` }, { transform: "translate(0, 0)" }];
      go(e, way);
      // The pill under the open page goes with its name, by the very same move: an added one is drawn a picture later.
      const pill = e.matches(".tab.on") || e.querySelector(".tab.on") ? e.parentElement!.querySelector(":scope > .pill") : null;
      if (pill) go(pill, way);
    }
  };
}
