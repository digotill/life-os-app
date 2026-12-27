// Small helpers for what moves on the page Updates.
import { tick } from "svelte";

/** True when Windows asks for less motion: then things on this page change at once. */
export const calm = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
export const main = () => document.querySelector<HTMLElement>("main.main");

/** Makes a change that takes `el` away, and what stood under it slides up to its new place. */
export async function slideUp(el: HTMLElement, change: () => void) {
  const root = el.closest("[data-fold]"), under: HTMLElement[] = [];
  for (let n: Element | null = el; n && n !== root; n = n.parentElement) for (let s = n.nextElementSibling; s; s = s.nextElementSibling) if (s instanceof HTMLElement) under.push(s);
  const was = under.map((e) => e.getBoundingClientRect().top);
  change();
  await tick();
  if (calm()) return;
  under.forEach((e, i) => {
    const d = e.isConnected ? was[i] - e.getBoundingClientRect().top : 0;
    if (Math.abs(d) > 0.5) e.animate({ transform: [`translateY(${d}px)`, "none"] }, { duration: 280, easing: "cubic-bezier(0.32, 0.72, 0, 1)" });
  });
}

/** After a story went: the keyboard goes on with the one in its place, else with the next one on the page that is still there. */
export function goOn(from: Element, there: () => Element | null | undefined) {
  const all = [...document.querySelectorAll<HTMLElement>(".paper button[aria-expanded]")], at = all.indexOf(from as HTMLElement);
  return () => {
    const next = there() ?? all.slice(at + 1).find((b) => b.isConnected) ?? all.slice(0, Math.max(at, 0)).findLast((b) => b.isConnected) ?? document.querySelector(".paper button");
    (next as HTMLElement | null)?.focus({ preventScroll: true });
  };
}

/** Notes where the parts stand. The function it gives back lets each one glide to its new place, after new data changed the heights. */
export function glide(parts: HTMLElement[]): () => void {
  const was = parts.map((e) => e.getBoundingClientRect().top);
  return () => {
    if (calm()) return;
    parts.forEach((e, i) => {
      const d = e.isConnected ? was[i] - e.getBoundingClientRect().top : 0;
      if (Math.abs(d) > 0.5 && Math.abs(d) < innerHeight) e.animate({ transform: [`translateY(${d}px)`, "none"] }, { duration: 280, easing: "cubic-bezier(0.32, 0.72, 0, 1)" });
    });
  };
}
