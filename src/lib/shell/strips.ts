// The menu, the tabs and the add field of Plan float over a page at three heights. Once the page is scrolled, nothing of it shows between
// or beside them: the page itself ends at the foot of the strips, by a mask (`main.passed` in app.css). So the ground behind stays whole,
// also the light of Glass, and nothing is blurred. --foot is the foot of the strips, set beside --top.

/** Who hears of it when the end of a page changes: over a wallpaper that is no mask but the wallpaper itself (look/Backdrop.svelte). */
const ears = new Set<() => void>();
export const onStrips = (run: () => void) => { ears.add(run); return () => ears.delete(run); };
const tell = () => { for (const run of ears) run(); };

/** On each <main>: it is scrolled, or it is not. */
export function passes(main: HTMLElement) {
  const look = () => { const was = main.classList.contains("passed"); if (main.classList.toggle("passed", main.scrollTop > 0) !== was) tell(); };
  main.addEventListener("scroll", look, { passive: true });
  look();
  return { destroy: () => main.removeEventListener("scroll", look) };
}

/** The mask of a page with a strip of its own that stands: it ends at the foot of that strip, as far as its column goes, and the strip stays. */
export function maskWith(s: { x: number; y: number; w: number; h: number; round: number; to: number }): string {
  const fade = (foot: string) => `linear-gradient(transparent ${foot}, #000 calc(${foot} + 14px))`;
  const hole = `url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg'%3E%3Crect width='100%25' height='100%25' rx='${s.round}'/%3E%3C/svg%3E")`;
  const under = `${fade(`${s.y + s.h}px`)} 0 0 / ${s.to}px 100% no-repeat`, beside = `${fade("var(--foot)")} ${s.to}px 0 / 100% 100% no-repeat`;
  return `${hole} ${s.x}px ${s.y}px / ${s.w}px ${s.h}px no-repeat, ${under}, ${beside}`;
}

/** On a sticky strip of the page itself, such as the add field of Plan. A page that is left stays built, and may come back in a half. */
export function strip(node: HTMLElement) {
  let main: HTMLElement | null = null, io: IntersectionObserver | undefined, mine = "";
  const clear = () => { if (mine && main?.style.getPropertyValue("--strip") === mine) main.style.removeProperty("--strip"); if (mine) { mine = ""; tell(); } };
  const lay = () => {
    const m = main!.getBoundingClientRect(), z = m.width / main!.offsetWidth || 1, r = node.getBoundingClientRect(), c = node.parentElement!.getBoundingClientRect();
    const px = (n: number) => Math.round((n / z) * 10) / 10, wide = main!.offsetWidth, right = px(c.right - m.left);
    main!.style.setProperty("--strip", maskWith({
      x: px(r.left - m.left), y: px(r.top - m.top), w: px(r.width), h: px(r.height), round: Math.min(px(r.height) / 2, parseFloat(getComputedStyle(node).borderTopLeftRadius || "0") || parseFloat(getComputedStyle(node.firstElementChild!).borderTopLeftRadius) || 0),
      to: wide - right < 60 ? wide : right + 20, // what stands beside the column, such as the goals, goes on as before
    }));
    mine = main!.style.getPropertyValue("--strip");
    tell();
  };
  const watch = () => {
    io?.disconnect();
    const css = getComputedStyle(node), top = parseFloat(css.top);
    clear();
    main = node.closest("main");
    if (!main || !node.offsetHeight || css.position !== "sticky" || !(top >= 0)) return; // away, or on the phone, where it goes with the page
    io = new IntersectionObserver((all) => { const e = all.at(-1)!; if (e.boundingClientRect.height && e.rootBounds && e.boundingClientRect.top < e.rootBounds.top) lay(); else clear(); }, { root: main, rootMargin: `${-top - 1}px 0px 0px 0px`, threshold: [0, 0.9, 1] });
    io.observe(node);
  };
  const ro = new ResizeObserver(watch); // the window, the column or the strip has another size
  ro.observe(node);
  return { destroy: () => { io?.disconnect(); ro.disconnect(); clear(); } };
}
