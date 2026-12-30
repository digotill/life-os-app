// A layer over the whole window, such as the player, the reader or one big picture. It has the focus while it is open, Tab goes
// round inside it, and what had the focus before gets it back. Put it after `use:portal`: a node that is moved loses the focus.

// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { here, pathOf } from "../shell/here.ts";
// @ts-expect-error the same
import { windowSize } from "../shell/half-place.ts";

/** The place Tab goes to from `at` in a ring of `n`: -1 is outside the ring, on the layer itself. */
export const ringStep = (at: number, n: number, back: boolean) => (n < 1 ? -1 : at < 0 ? (back ? n - 1 : 0) : (at + (back ? n - 1 : 1)) % n);

const CAN = "button, input, select, textarea, a[href], [tabindex]";

/** `back` names what gets the focus at the end, when that is not what had it: the tile of the last picture he looked at. */
export function dialog(node: HTMLElement, back?: () => HTMLElement | null | undefined) {
  const from = document.activeElement as HTMLElement | null;
  if (!node.hasAttribute("tabindex")) node.tabIndex = -1;
  node.style.outline = "none";
  // a field that asks for the focus lost it when the layer moved to the body
  queueMicrotask(() => { if (!node.contains(document.activeElement)) (node.querySelector<HTMLElement>("[autofocus]") ?? node).focus({ preventScroll: true }); });
  function key(e: KeyboardEvent) {
    if (e.key !== "Tab" || e.ctrlKey || e.altKey || e.metaKey) return;
    const ring = [...node.querySelectorAll<HTMLElement>(CAN)].filter((x) => x.tabIndex >= 0 && !x.matches(":disabled") && x.checkVisibility({ visibilityProperty: true }));
    const to = ringStep(ring.indexOf(document.activeElement as HTMLElement), ring.length, e.shiftKey);
    e.preventDefault();
    (ring[to] ?? node).focus();
  }
  /** A button pressed with the mouse does not keep the focus, or the next Space would press it again in place of playing the film. It is not
      told: the hand is still on it, and "Remove it?" forgets its question on "blur", so the second press would only ask again. */
  const quiet = (e: Event) => e.stopImmediatePropagation();
  const click = (e: MouseEvent) => {
    if (!e.detail || !(e.target as Element).closest("button")) return;
    addEventListener("blur", quiet, true);
    node.focus({ preventScroll: true });
    removeEventListener("blur", quiet, true);
  };
  node.addEventListener("click", click);
  // on the window: a click on a plain part leaves the focus on the page behind
  addEventListener("keydown", key);
  return {
    update(b?: typeof back) { back = b; },
    destroy() {
      node.removeEventListener("click", click);
      removeEventListener("keydown", key);
      const now = document.activeElement;
      // Something else took it meanwhile. A button that goes away with the layer (goesIn in case.ts) is nothing else.
      if (now && now !== document.body && !node.contains(now) && !now.closest("[data-gone]")) return;
      const to = back?.() ?? from;
      if (to?.isConnected) to.focus({ preventScroll: true });
    },
  };
}

const PRESS = ["pointerdown", "mousedown", "pointerup", "mouseup", "click", "dblclick"], TWICE = 400;
/** For what covers the whole window, such as a film: it covers it from the first frame, and when it goes, what lies below stands as it was. Each page is scrolled as far as before,
    also when the window was larger meanwhile, and the second half of a double press on the x reaches nothing: the x of the app lies there.
    A press on a picture on its way (fly.ts) is no such first half: the next one turns it round again, however quick.
    A wall of pictures says `false`: it goes to the last one he looked at. */
export function stands(node: HTMLElement, scroll = true) {
  node.dispatchEvent(new CustomEvent("introstart")); // it is there at once: the entrance of a new part (ui/glides.ts) would show the page through it
  const page = here(), size = () => Object.values(windowSize()).join(), first = size();
  const was = [...document.querySelectorAll("main")].map((m) => ({ m, y: m.scrollTop, shows: m.querySelector(":scope > .page") }));
  const back = () => { for (const { m, y, shows } of was) if (shows?.parentElement === m && Math.abs(m.scrollTop - y) > 0.5) m.scrollTo({ top: y, behavior: "instant" }); };
  let last = { at: -TWICE, x: 0, y: 0 };
  const click = (e: MouseEvent) => { if (e.detail && (e.target as Element).closest("button")) last = { at: performance.now(), x: e.screenX, y: e.screenY }; };
  node.addEventListener("click", click, true);
  return {
    destroy() {
      node.removeEventListener("click", click, true);
      const left = TWICE - (performance.now() - last.at);
      if (left > 0) {
        const eat = (e: Event) => { if (Math.hypot((e as MouseEvent).screenX - last.x, (e as MouseEvent).screenY - last.y) < 12) { e.stopImmediatePropagation(); e.preventDefault(); } };
        for (const t of PRESS) addEventListener(t, eat, true);
        setTimeout(() => { for (const t of PRESS) removeEventListener(t, eat, true); }, left);
      }
      if (!scroll || (page && !page.on)) return; // or another page stands there now
      back();
      if (size() === first) return;
      // It left the full screen: the window comes back to its size a moment later, and the halves are laid out in the frame after.
      const seen = () => { requestAnimationFrame(() => requestAnimationFrame(back)); if (size() === first) end(); }, end = () => removeEventListener("resize", seen);
      addEventListener("resize", seen);
      setTimeout(end, 1500);
    },
  };
}

/** A page inside the page, such as an open series: it opens at the top, Tab starts in it, and on the way back the page stands where it was
    (`was`, leftAt() of $lib/motion) and the cover with this `data-grow` has the focus again. */
export function inner(node: HTMLElement, { was, grow = "" }: { was: number; grow?: string }) {
  const pane = () => node.closest("main"), page = here(), path = pathOf(page), round = node.parentElement;
  pane()?.scrollTo(0, 0);
  const lost = () => !document.activeElement || document.activeElement === document.body;
  node.tabIndex = -1;
  node.style.outline = "none";
  queueMicrotask(() => { if (lost() || !node.contains(document.activeElement)) node.focus({ preventScroll: true }); });
  return {
    /** Another title in the same place: it starts at the top too, and the way back leads to its cover. */
    update(next: { grow?: string }) {
      if ((next.grow ?? "") === grow) return;
      grow = next.grow ?? "";
      pane()?.scrollTo(0, 0);
      if (lost() || !node.contains(document.activeElement)) node.focus({ preventScroll: true });
    },
    destroy() {
      const box = pane() ?? round?.closest("main"); // Svelte takes the node out first; what stood round it is still in the page, in either half
      requestAnimationFrame(() => {
        if (pathOf(page) !== path) return; // he left for another page
        box?.scrollTo(0, was);
        if (!lost()) return;
        const cover = [...document.querySelectorAll<HTMLElement>("[data-grow]")].find((e) => e.dataset.grow === grow);
        cover?.closest<HTMLElement>(".open")?.focus({ preventScroll: true });
      });
    },
  };
}
