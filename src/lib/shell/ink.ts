// The pill that marks the open page runs to the next one like a drop of ink: the edge in front leaves first, the other follows
// 70 ms later, so it stretches on the way. Only its transform moves, so it glides while the next page is still being built.
/** Where the pill lies along its row, or down its list. */
export type Spot = { at: number; size: number };
/** `tab`: what it marks. Another tab is a run, the same one at another place is not. `size` 0: nothing to mark, it fades where it is. */
export type Pill = Spot & { tab?: Element; down?: boolean };

/** The chosen tab of a row, or of a list with `down`, as a place for the pill. */
export function measure(box: HTMLElement | undefined, down = false): Pill | undefined {
  if (!box) return;
  const tab = box.querySelector(".tab.on");
  if (!tab) return { at: 0, size: 0 };
  // Rects, not offsetLeft: a name of the bar sits in a wrapper for its popover. Rounded, so a press scale does not move the pill.
  // `z`: the row over a half is as small as its page (split-logic.ts).
  const b = box.getBoundingClientRect(), e = tab.getBoundingClientRect(), z = b.width / box.offsetWidth || 1;
  // A row that scrolls sideways takes its pill along.
  // A name that still glides (room.ts) is measured where it will stand.
  const off = [tab, tab.parentElement!].map((n) => (n === box ? "none" : getComputedStyle(n).transform)).filter((t) => t !== "none").reduce((sum, t) => sum + new DOMMatrix(t)[down ? "f" : "e"], 0);
  const at = (down ? (e.top - b.top) / z - box.clientTop + box.scrollTop : (e.left - b.left) / z - box.clientLeft + box.scrollLeft) - off;
  return { at: Math.round(at), size: Math.round(at + (down ? e.height : e.width) / z) - Math.round(at), tab, down };
}

/** The chosen tab in the middle of a row that does not fit. */
export function centre(box: HTMLElement | undefined) {
  const el = box?.querySelector<HTMLElement>(".tab.on");
  if (!box || !el) return;
  const b = box.getBoundingClientRect(), e = el.getBoundingClientRect();
  box.scrollLeft += (e.left - b.left - (b.width - e.width) / 2) / (b.width / box.offsetWidth || 1);
}

const RUN = 320, LAG = 70, ALL = RUN + LAG, STEPS = 24;
const MOST = 1.6; // the longest it gets: a scaled pill loses its round ends, and over a long way it covered half the menu
const ease = (t: number) => 1 - (1 - Math.min(1, Math.max(0, t))) ** 4.5; // the same as --ease-out

/** The drop when `share` (0 to 1) of its run is over. */
export function drop(from: Spot, to: Spot, share: number): Spot {
  const first = ease((share * ALL) / RUN), late = ease((share * ALL - LAG) / RUN), on = to.at > from.at;
  const near = from.at + (to.at - from.at) * (on ? late : first);
  const far = from.at + from.size + (to.at + to.size - from.at - from.size) * (on ? first : late);
  const size = Math.min(far - near, Math.max(from.size, to.size) * MOST);
  return { at: on ? far - size : near, size }; // too long: the edge behind is pulled along
}

/** `use:ink={pill}`: places the pill, and runs it from where it is now when the tab changed, also halfway through a run. */
export function ink(el: HTMLElement, pill: Pill) {
  let now: Pill = { at: 0, size: 0 }, from: Spot | undefined, run: Animation | undefined;
  function update(to: Pill) {
    if (!to.size || (to.at === now.at && to.size === now.size && to.tab === now.tab)) { now = { ...now, size: to.size && now.size, tab: to.tab }; return; }
    const share = run?.effect?.getComputedTiming().progress;
    const here = run && from && share != null ? drop(from, now, share) : now;
    el.style[to.down ? "top" : "left"] = `${to.at}px`;
    el.style[to.down ? "height" : "width"] = `${to.size}px`;
    const moves = now.size && (run || to.tab !== now.tab);
    run?.cancel();
    run = undefined;
    if (moves) {
      from = here;
      const way = to.down ? "Y" : "X";
      const frames = Array.from({ length: STEPS + 1 }, (_, i) => {
        const d = drop(here, to, i / STEPS);
        return { transform: `translate${way}(${d.at + d.size / 2 - to.at - to.size / 2}px) scale${way}(${d.size / to.size})` };
      });
      const mine = (run = el.animate(frames, ALL));
      mine.onfinish = () => { if (run === mine) run = undefined; };
    }
    now = to;
  }
  update(pill);
  return { update, destroy: () => run?.cancel() };
}
