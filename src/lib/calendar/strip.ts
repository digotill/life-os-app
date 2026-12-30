// The day changes: tomorrow comes from the right, yesterday from the left. Every page that was seen stands on one strip, side by side,
// and the strip runs to the new one. Next pressed five times fast runs on in one move. Only for a mouse or a finger, never for a key.
//
// The markup: a window `[data-strip]` with one `[data-pane]` in it, which fills it. All windows of a page run together.
// The pages that leave are pictures: copies nobody can press, gone when the strip stands still.
import { moments, Moving } from "./spring";

const K = 420;
const now = () => document.timeline.currentTime as number;

type Row = { win: HTMLElement; live: HTMLElement; old: { el: HTMLElement; i: number }[] };

export class Strip {
  #s = new Moving(0, K);
  #rows = new Map<HTMLElement, Row>();
  #runs: Animation[] = [];

  /** Changes the page with `change` and lets it come in from its side. `dir`: 1 is later. */
  async run(box: HTMLElement, dir: number, change: () => Promise<unknown>) {
    const here = this.#s.to, tops = new Map<HTMLElement, number>();
    const hours = [...box.querySelectorAll<HTMLElement>("[data-hour]")].map((e) => [e, e.getBoundingClientRect().top] as const);
    for (const win of box.querySelectorAll<HTMLElement>("[data-strip]")) {
      const live = win.querySelector<HTMLElement>(":scope > [data-pane]");
      if (!live) continue;
      const r = live.getBoundingClientRect(), el = live.cloneNode(true) as HTMLElement;
      el.querySelectorAll(".pop-at, .popwrap").forEach((x) => x.remove());
      el.inert = true;
      el.ariaHidden = "true";
      delete el.dataset.pane;
      el.dataset.gone = "";
      el.style.cssText += `;position:absolute;left:0;top:0;margin:0;width:${win.clientWidth}px;height:${live.offsetHeight}px`;
      const row = this.#rows.get(win) ?? { win, live, old: [] };
      row.old.push({ el, i: here });
      if (row.old.length > 4) row.old.shift()!.el.remove(); // the oldest is far out of sight
      this.#rows.set(win, row);
      win.append(el);
      if (live.scrollTop) el.scrollTop = live.scrollTop;
      tops.set(el, r.top);
    }
    await change();
    // Where each picture stood on the screen: the rows above it may have another height now.
    for (const [win, row] of this.#rows) {
      const live = win.isConnected && win.querySelector<HTMLElement>(":scope > [data-pane]");
      if (!live) { this.#rows.delete(win); continue; }
      row.live = live;
      const top = win.getBoundingClientRect().top;
      for (const o of row.old) if (tops.has(o.el)) o.el.style.top = `${tops.get(o.el)! - top}px`;
    }
    // A window that the new page brought comes in with it.
    for (const win of box.querySelectorAll<HTMLElement>("[data-strip]")) {
      const live = win.querySelector<HTMLElement>(":scope > [data-pane]");
      if (live && !this.#rows.has(win)) this.#rows.set(win, { win, live, old: [] });
    }
    // The row over the hours is as high as the day needs, so the hours stand elsewhere now: they glide there from beside the old page.
    // Counted, not measured: TimeGrid makes an hour taller only when the browser has told it the new room.
    const by = hours.map(([e, top]) => { const r = e.closest(".scroll")!; return top - r.getBoundingClientRect().top - (Number(e.dataset.hour) * (r.clientHeight - 4)) / 24; });
    hours.forEach(([e], i) => { e.getAnimations().forEach((a) => a.id === "hour" && a.cancel()); if (Math.abs(by[i]) >= 1) e.animate({ transform: [`translateY(${by[i].toFixed(2)}px)`, "none"] }, { id: "hour", duration: 300, easing: "cubic-bezier(0.23, 1, 0.32, 1)" }); });
    const t = now();
    this.#s.go(here + Math.sign(dir), t);
    const wide = Math.max(1, ...[...this.#rows.keys()].map((w) => w.clientWidth));
    const ms = Math.ceil(this.#s.left(t, 0.2 / wide)), at = moments(ms).map((m) => ({ offset: ms ? m / ms : 1, s: this.#s.at(t + m)[0] }));
    at[at.length - 1].s = this.#s.to;
    const old = this.#runs;
    this.#runs = [];
    for (const row of this.#rows.values()) {
      row.win.dataset.running = "";
      const w = row.win.clientWidth;
      for (const { el, i } of [...row.old, { el: row.live, i: this.#s.to }])
        this.#runs.push(el.animate(at.map(({ offset, s }) => ({ offset, transform: `translateX(${((i - s) * w).toFixed(2)}px)` })), { duration: ms, fill: "forwards" }));
    }
    old.forEach((a) => a.cancel());
    const last = this.#runs[0];
    if (last) last.onfinish = () => this.#runs[0] === last && this.stop();
    else this.stop();
  }

  /** Stands still at once: the pictures go. */
  stop() {
    this.#s.jump(0);
    for (const { win, old } of this.#rows.values()) { delete win.dataset.running; old.forEach((o) => o.el.remove()); }
    this.#rows.clear();
    this.#runs.forEach((a) => a.cancel());
    this.#runs = [];
  }
}
