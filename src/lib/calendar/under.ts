import { phone } from "$lib/phone";

/** `use:under={button}`: a small card stands under what was pressed, or above it when there is no room. On a phone it is a sheet, and its CSS places it. */
export function under(node: HTMLElement, by: Element) {
  if (phone.current) return;
  const r = by.getBoundingClientRect(), h = node.offsetHeight, up = r.bottom + 6 + h > innerHeight - 8 && r.top - 6 - h > 8;
  node.style.left = `${Math.max(8, Math.min(r.left, innerWidth - node.offsetWidth - 8))}px`;
  node.style.top = `${up ? r.top - 6 - h : Math.max(8, Math.min(r.bottom + 6, innerHeight - 8 - h))}px`;
  node.style.transformOrigin = `24px ${up ? "100%" : "0"}`;
}
