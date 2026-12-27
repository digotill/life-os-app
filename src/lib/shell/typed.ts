// Typed words that no button has saved yet, and the pages on a new day.
import { undo } from "$lib/undo.svelte";

/** The fields typed in; the layout adds them. */
export const typed = new WeakSet<EventTarget>();
/** Every form clears or closes once it is saved, so typed text still in one is not saved. */
const FIELDS = 'form:not([role=search], .pop) :is(input:not([type]), input[type="text"], textarea)';
const typedIn = (root: ParentNode, where: string) => [...root.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>(where)].find((f) => typed.has(f) && f.value.trim());

/** The first field with typed text that is not saved. `where` is another set of fields than the page's own forms. */
export const unsaved = (where = `.main ${FIELDS}`) => typedIn(document, where);
/** The same in every form that is there: also in a window over the page, in the menu and on the morning page. */
export const anywhere = () => typedIn(document, FIELDS);
/** This part of a page has some, also while the page is not the one that shows. */
export const words = (root: Element) => !!typedIn(root, FIELDS);

/** True, with that field shown and a short line said, when the page holds typed text. */
export function stay(): boolean {
  const el = unsaved();
  if (!el) return false;
  reach(el);
  undo.problem = "Not saved yet";
  return true;
}
/** Goes into a field, also one in a closed fold. */
export function reach(el: HTMLElement) {
  const fold = el.closest("details");
  if (fold) fold.open = true;
  el.focus();
}

/** A window left open past midnight: `turned` runs once on the new day, within half a minute, and back at a computer that slept at the
    first touch. Nothing is built again, so all that is open stays open. */
export function newDay(turned: () => void): () => void {
  let day = new Date().getDate();
  const look = () => { const now = new Date().getDate(); if (now !== day) { day = now; turned(); } };
  const HANDS = ["pointermove", "pointerdown", "keydown", "wheel"];
  for (const n of HANDS) window.addEventListener(n, look, { capture: true, passive: true });
  const t = setInterval(look, 30_000);
  return () => { clearInterval(t); for (const n of HANDS) window.removeEventListener(n, look, { capture: true }); };
}
