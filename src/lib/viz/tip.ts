// The only tooltips: the exact value of a chart mark, `use:tip={"Mon 4 Jan: 3 sessions"}`, and the whole of a name while it is cut (`cutNames`).
// One shared bubble. On marks it appears at once and, once open, glides from mark to mark. It animates only opacity and transform.
import { boxOf, spotOf, windowSize } from "$lib/shell/half-place";

let bubble: HTMLDivElement | null = null;
let hide = 0;

function make() {
  const b = document.createElement("div");
  b.setAttribute("role", "tooltip");
  // The surface of .float, without its class: this one is always in the page, and .float means that something is open.
  b.style.cssText = "position:fixed;z-index:90;left:0;top:0;pointer-events:none;opacity:0;padding:5px 10px;border-radius:12px;font-size:12.5px;font-weight:600;line-height:1.3;width:max-content;font-variant-numeric:tabular-nums;overflow-wrap:anywhere;color:var(--ink);background:var(--glass-float);border:1px solid var(--glass-edge);box-shadow:var(--shadow-float),var(--glass-shine);backdrop-filter:var(--glass-blur);transition:opacity 120ms var(--ease-out),transform 140ms var(--ease-out);";
  document.body.appendChild(b);
  addEventListener("scroll", () => { if (!document.activeElement?.matches(":focus-visible")) b.style.opacity = "0"; }, true); // the mark moves, the fixed bubble would not
  return b;
}

function show(el: Element, text: string) {
  if (!text) return;
  bubble ??= make();
  clearTimeout(hide);
  const warm = bubble.style.opacity === "1";
  bubble.textContent = text;
  const card = el.closest(".card, .stat"), c = card ? boxOf(card) : { left: 8, right: windowSize().w - 8, top: 8, bottom: windowSize().h };
  bubble.style.maxWidth = `${Math.max(120, c.right - c.left - 12)}px`; // a long tip wraps instead of leaving its card
  const r = boxOf(el), w = bubble.offsetWidth, h = bubble.offsetHeight;
  // Stays inside the card the mark is in: above the mark, else inside a tall mark below its top, else under a small one.
  const x = Math.max(c.left + 6, Math.min(c.right - w - 6, r.left + r.width / 2 - w / 2));
  const above = r.top - h - 8;
  const y = above >= c.top + 36 ? above : r.height > h + 24 ? r.top + 8 : Math.min(r.bottom + 8, c.bottom - h - 4);
  if (!warm) bubble.style.transition = "opacity 120ms var(--ease-out)"; // a cold bubble only fades in
  bubble.style.transform = `translate(${x}px, ${y}px)`;
  if (!warm) { void bubble.offsetWidth; bubble.style.transition = "opacity 120ms var(--ease-out),transform 140ms var(--ease-out)"; }
  bubble.style.opacity = "1";
}
/** At once: the page of its mark is put away, and a mark that is taken out says no pointerleave. */
export const dropTip = () => { if (bubble) bubble.style.opacity = "0"; };
const off = () => { hide = window.setTimeout(() => bubble && (bubble.style.opacity = "0"), 60); };

/** Svelte action: shows `text` over the element while the pointer or keyboard focus is on it. */
export function tip(el: HTMLElement | SVGElement, text: string) {
  let t = text;
  const on = () => show(el, t);
  el.addEventListener("pointerenter", on);
  el.addEventListener("pointerleave", off);
  el.addEventListener("focus", on);
  el.addEventListener("blur", off);
  return {
    update(next: string) { t = next; if (bubble?.style.opacity === "1" && el.matches(":hover")) show(el, t); },
    destroy() { el.removeEventListener("pointerenter", on); el.removeEventListener("pointerleave", off); el.removeEventListener("focus", on); el.removeEventListener("blur", off); if (el.matches(":hover, :focus")) off(); }, // only the mark that owns the bubble hides it
  };
}

const LONG = 160; // more than this is a text, not a name
/** Only while it is really cut: a line that runs out of its box, or lines past the clamp. */
function cut(el: Element): boolean {
  const s = getComputedStyle(el), lines = s.webkitLineClamp !== "none";
  if (!lines && s.textOverflow !== "ellipsis") return false;
  const more = lines ? el.scrollHeight > el.clientHeight + (parseFloat(s.lineHeight) || 16) / 2 : el.scrollWidth > el.clientWidth;
  return more && el.checkVisibility({ opacityProperty: true });
}
/** The whole name. A name in two parts, where only the first is cut, says it in `data-full`. */
const whole = (el: Element) => (el.closest<HTMLElement>("[data-full]")?.dataset.full ?? (el as HTMLElement).innerText ?? "").replace(/\s+/g, " ").trim();
const isName = (el: Element) => { const n = whole(el).length; return n > 0 && n <= LONG && cut(el); };

/** The cut name at a point: what lies there itself, or what lies under the press area of the same card. Never the page under a window. */
function nameAt(x: number, y: number): Element | undefined {
  const [top, ...under] = document.elementsFromPoint(x, y);
  if (!top) return;
  const part = top.closest("button, a")?.parentElement, near = part && !part.querySelector("main") ? part : top;
  return [top, ...under].find((el) => (el.contains(top) || near.contains(el)) && isName(el));
}

/** Call once: a name that is cut shows whole after the mouse rests on it, or when a key reaches it. */
export function cutNames(): () => void {
  let el: Element | null = null, timer = 0, from = [0, 0];
  const drop = () => { clearTimeout(timer); timer = 0; if (el) off(); el = null; };
  /** A mark has its own words in the bubble. */
  const open = (next?: Element) => { if (!next || bubble?.style.opacity === "1") return; el = next; show(el, whole(el)); };
  const move = (e: PointerEvent) => {
    if (e.buttons || e.pointerType === "touch") return drop();
    const { x, y } = spotOf(e); // in the window, also over a half
    if (el) {
      const r = boxOf(el);
      if (el.isConnected && x >= r.left && x <= r.right && y >= r.top && y <= r.bottom) return;
      drop();
    }
    if (Math.hypot(x - from[0], y - from[1]) < 6) return; // also after a press: the hand on a pressed name brings no bubble
    clearTimeout(timer);
    from = [x, y];
    timer = window.setTimeout(() => { timer = 0; open(nameAt(x, y)); }, 350);
  };
  const focus = (e: Event) => {
    const t = e.target as Element;
    drop();
    if (t.matches?.(":is(button, a):focus-visible")) timer = window.setTimeout(() => { timer = 0; open([t, ...t.querySelectorAll("*")].find(isName)); }, 350);
  };
  const on = [["pointermove", move], ["focusin", focus], ["focusout", drop], ["pointerdown", drop], ["keydown", drop], ["scroll", drop]] as [string, EventListener][];
  for (const [n, f] of on) addEventListener(n, f, { capture: true, passive: true });
  document.documentElement.addEventListener("pointerleave", drop);
  return () => { drop(); for (const [n, f] of on) removeEventListener(n, f, true); document.documentElement.removeEventListener("pointerleave", drop); };
}
