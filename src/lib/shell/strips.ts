// The menu, the tabs and the add field of Plan float over a page at three heights. Once the page is scrolled, nothing of it shows between
// or beside them: the page itself ends at the foot of the strips, by a mask (`main.passed` in app.css). So the ground behind stays whole,
// also the light of Glass, and nothing is blurred. --foot is the foot of the strips, set beside --top.

import { untrack } from "svelte";
import { halfOf } from "./half-place";
import { inBox } from "./keep.svelte";
import { maskWith, veilAt } from "./split-logic";

/** Who hears of it when the end of a page changes: over a wallpaper that is no mask but the wallpaper itself (look/Backdrop.svelte). */
const ears = new Set<() => void>(), shades = new Set<() => void>();
/** `shade`: only how much is hidden changed, so nothing has to be measured again. */
export const onStrips = (run: () => void, shade: () => void) => { ears.add(run); shades.add(shade); return () => { ears.delete(run); shades.delete(shade); }; };
const tell = () => { for (const run of ears) run(); };

/** The large pictures that begin at the edge of the window, behind the strips (media/Hero.svelte). Such a page does not end at the strips at
    once: that looked as if its top went away in one jump. The picture goes on behind them, and they close as its foot comes by. */
const bleeding = new Set<HTMLElement>(), looks = new Set<() => void>(), veils = new WeakMap<Element, number>();
export const veilOf = (main: Element) => veils.get(main) ?? 1;
export function bleeds(hero: HTMLElement) {
  const all = () => { for (const look of looks) look(); };
  bleeding.add(hero);
  all();
  return { destroy: () => { bleeding.delete(hero); all(); } };
}
function veil(main: HTMLElement) {
  const hero = [...bleeding].find((e) => main.contains(e) && e.offsetHeight), was = veilOf(main);
  let now = 1;
  if (hero) {
    const m = main.getBoundingClientRect(), z = m.width / main.offsetWidth || 1, foot = -(hero.firstElementChild as HTMLElement).offsetTop - 14; // its picture says how much stands over it
    now = Math.round(veilAt((hero.getBoundingClientRect().bottom - m.top) / z + parseFloat(getComputedStyle(hero).marginBottom) - foot) * 1000) / 1000;
  }
  if (now === was) return;
  veils.set(main, now);
  for (const e of [main, main.querySelector<HTMLElement>(".wash.strips")]) e?.style.setProperty("--veil", `${now}`);
  for (const run of shades) run();
}

/** On each <main>: it is scrolled, or it is not. */
export function passes(main: HTMLElement) {
  const look = () => { veil(main); const was = main.classList.contains("passed"); if (main.classList.toggle("passed", main.scrollTop > 0) !== was) tell(); };
  main.addEventListener("scroll", look, { passive: true });
  looks.add(look);
  look();
  return { destroy: () => { looks.delete(look); main.removeEventListener("scroll", look); } };
}

/** The strips that stay at the top of their page. */
const own = new Set<HTMLElement>();
/** This page has one of them now, stuck or not yet. */
export const staysIn = (main: Element) => [...own].some((e) => main.contains(e) && e.offsetHeight);

/** On a sticky strip of the page itself, such as the add field of Plan. `parts`: what of it stays, when that is not all of it. A page that is left stays built, and may come back in a half. */
export function strip(node: HTMLElement, parts?: string) {
  let main: HTMLElement | null = null, io: IntersectionObserver | undefined, mine = "";
  const clear = () => { if (mine && main?.style.getPropertyValue("--strip") === mine) { for (const k of ["--strip", "--strip-whole", "--strip-end"]) main.style.removeProperty(k); } if (mine) { mine = ""; tell(); } };
  const lay = () => {
    const m = main!.getBoundingClientRect(), z = m.width / main!.offsetWidth || 1, c = node.parentElement!.getBoundingClientRect();
    const half = halfOf(main), edge = 1 / (half?.z ?? z) / devicePixelRatio; // the browser rounds a hole outward: one line of what goes by behind the field stood beside it, like a glow
    const px = (n: number) => Math.round((n / z) * 10) / 10, wide = main!.offsetWidth, right = px(c.right - m.left);
    const hole = (e: Element) => {
      const b = e.getBoundingClientRect();
      return { x: px(b.left - m.left) + edge, y: px(b.top - m.top) + edge, w: px(b.width) - 2 * edge, h: px(b.height) - 2 * edge, round: Math.min(px(b.height) / 2, parseFloat(getComputedStyle(e).borderTopLeftRadius || "0") || parseFloat(getComputedStyle(e.firstElementChild ?? e).borderTopLeftRadius) || 0) };
    };
    const at = { ...hole(node), to: wide - right < 60 ? wide : right + 20 }; // what stands beside the column, such as the projects, goes on as before
    // All is read before the first of them is written: after each one the browser works out the whole page anew.
    const foot = parseFloat(getComputedStyle(main!).getPropertyValue("--foot")) || 0, holes = parts ? [...node.querySelectorAll(parts)].filter((e) => e.checkVisibility()).map(hole) : undefined;
    main!.style.setProperty("--strip-whole", maskWith({ ...at, holes: [] })); // over a wallpaper nothing has to be left open: the strip lies under these (look/Backdrop.svelte)
    main!.style.setProperty("--strip-end", `${Math.ceil(Math.max(at.y + at.h, foot)) + 14}px`); // no higher than what it hides: its empty rest drew a thin line at its edge
    main!.style.setProperty("--strip", maskWith({ ...at, holes }));
    mine = main!.style.getPropertyValue("--strip");
    tell();
  };
  const watch = () => {
    io?.disconnect();
    const css = getComputedStyle(node), top = parseFloat(css.top), now = node.closest("main");
    if (now !== main) { clear(); if (main) ro.unobserve(main); main = now; if (main) ro.observe(main); } // a half gets its --top after full screen, and with it another height
    if (!main || !node.offsetHeight || css.position !== "sticky" || !(top >= 0)) { own.delete(node); return clear(); }
    own.add(node); // away, or on the phone, where it goes with the page
    io = new IntersectionObserver((all) => { const e = all.at(-1)!; if (e.boundingClientRect.height && e.rootBounds && e.boundingClientRect.top < e.rootBounds.top) lay(); else clear(); }, { root: main, rootMargin: `${-top - 1}px 0px 0px 0px`, threshold: [0, 0.9, 1] });
    io.observe(node);
  };
  const ro = new ResizeObserver(watch); // the window, the half, the column or the strip has another size
  ro.observe(node);
  inBox(() => node, () => untrack(watch)); // the page goes on in the other half as it is: nothing gets another size, but another box scrolls it
  return { destroy: () => { io?.disconnect(); ro.disconnect(); own.delete(node); clear(); } };
}
