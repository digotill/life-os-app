// A list that is open in its window (Sheet.svelte): the window stands in the middle, so a line that comes or goes moves both of its edges.
// Here they glide, with the head, the lines and the foot: `use:linesGlide` on the box of the lines. The page itself has glides.ts for this.
// While it moves, the ground of the window is an empty plate, as in ui/fold.ts, so no text is laid out anew.

const EASE = "cubic-bezier(0.23, 1, 0.32, 1)", MS = 220, MOST = 60; // a longer list stands at once
type Place = { top: number; high: number; tops: Map<HTMLElement, number> };

export function linesGlide(lines: HTMLElement) {
  const sheet = lines.closest<HTMLElement>(".sheet")!, body = lines.parentElement!, runs = new Map<Element, Animation>();
  let was: Place | undefined, plate: HTMLElement | undefined, at = 0; // `at`: how far the lines were scrolled
  /** Where all of it stands, whatever is on its way: offsets know nothing of a move. */
  const look = (): Place => {
    const top = sheet.offsetTop, tops = new Map<HTMLElement, number>(), scroll = body.scrollTop;
    for (const e of sheet.children) if (e instanceof HTMLElement && e !== body && e !== plate) tops.set(e, top + e.offsetTop);
    for (const e of [...body.children, ...lines.children]) if (e instanceof HTMLElement && e !== lines) tops.set(e, top + e.offsetTop - scroll);
    at = scroll;
    return { top, high: sheet.offsetHeight, tops };
  };
  const shift = (e: Element) => parseFloat(getComputedStyle(e).translate.split(" ")[1] ?? "0") || 0; // of a glide that still runs
  const loose = () => { if (body.style.overflow) return; body.style.paddingRight = `${parseFloat(getComputedStyle(body).paddingRight) + body.offsetWidth - body.clientWidth}px`; body.style.overflow = "visible"; }; // the room of the scroll bar stays
  const firm = () => { body.style.overflow = body.style.paddingRight = ""; };
  function ground(a: { top: number; high: number }, b: Place) {
    if (!plate) {
      const s = getComputedStyle(sheet), { background, borderRadius, boxShadow, backdropFilter, borderColor } = s;
      plate = Object.assign(document.createElement("i"), { ariaHidden: "true" });
      plate.dataset.edge = plate.dataset.gone = "";
      plate.style.cssText = "position:absolute;z-index:-1;pointer-events:none;box-sizing:border-box;left:-1px;right:-1px;border:1px solid";
      Object.assign(plate.style, { background, borderRadius, boxShadow, backdropFilter, borderColor });
      sheet.append(plate);
      sheet.dataset.plate = "on";
    }
    const mine = plate, step = (p: { top: number; high: number }) => ({ top: `${p.top - b.top - 1}px`, height: `${p.high}px` });
    runs.get(sheet)?.cancel();
    const a1 = mine.animate([step(a), step(b)], { duration: MS, easing: EASE, fill: "forwards" });
    runs.set(sheet, a1);
    a1.onfinish = () => {
      mine.remove(); plate = undefined; runs.delete(sheet);
      sheet.dataset.plate = "off"; // its colours come back at once, not as a fade
      void getComputedStyle(sheet).backgroundColor;
      delete sheet.dataset.plate;
      firm();
    };
  }
  const see = new MutationObserver((all) => { if (all.some((r) => r.target === lines && [...r.addedNodes, ...r.removedNodes].some((n) => n instanceof HTMLElement))) change(); });
  const size = new ResizeObserver(() => { was = look(); }); // another width, a field that opens in a line
  function change() {
    const old = was, seen = plate && { top: plate.getBoundingClientRect().top, high: plate.offsetHeight }, now = (was = look());
    if (!old || lines.children.length > MOST || document.hidden) return;
    const off = new Map([...now.tops.keys()].map((e) => [e, runs.has(e) ? shift(e) : 0]));
    if (lines.offsetHeight <= body.clientHeight + 1) loose(); // all of it is in view: a line on its way is not cut, and brings no scroll bar
    if (Math.abs(old.high - now.high) > 0.5 || plate) ground(seen ? { top: seen.top - sheet.parentElement!.getBoundingClientRect().top, high: seen.high } : old, now);
    else firm();
    for (const [e, top] of now.tops) {
      const from = old.tops.get(e), d = from === undefined ? 0 : from + off.get(e)! - top;
      if (from !== undefined && Math.abs(d) < 0.5) continue;
      runs.get(e)?.cancel();
      const a = e.animate(from === undefined ? { opacity: [0, 1] } : { translate: [`0 ${d}px`, "0 0"] }, { duration: MS, easing: EASE });
      runs.set(e, a);
      a.onfinish = () => { if (runs.get(e) === a) runs.delete(e); };
    }
  }
  const scrolled = () => { if (was && body.scrollTop !== at) was = look(); };
  body.addEventListener("scroll", scrolled, { passive: true });
  see.observe(lines, { childList: true });
  size.observe(sheet);
  return { destroy() { see.disconnect(); size.disconnect(); body.removeEventListener("scroll", scrolled); } };
}
