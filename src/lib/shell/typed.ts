// Typed words that no button has saved yet, and the pages on a new day.
import { undo } from "$lib/undo.svelte";

/** The fields typed in; the layout adds them. */
export const typed = new WeakSet<EventTarget>();
/** Every form clears or closes once it is saved, so typed text still in one is not saved. `data-saves`: this one saves by itself, or only looks something up. */
const FIELDS = ':is(form:not([role=search], .pop, [data-saves]) :is(input:not([type]), input[type="text"], textarea), input[form]:not([data-saves]))'; // the second: a field that stands outside its form
const allIn = (root: ParentNode, where: string) => [...root.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>(where)].filter((f) => typed.has(f) && f.value.trim() && !f.closest("[data-gone]")); // a form that fades out was saved or closed
const typedIn = (root: ParentNode, where: string) => allIn(root, where)[0];

/** These fields bring their words to a file by themselves, and soon (mind/autosave.ts). */
export const selfSaving = new WeakSet<EventTarget>();
const SEEKS = "[role=search] *, [role=combobox], [enterkeyhint=search], .pop *, .xterm *", ONE = 'input:not([type]), input[type="text"], textarea';
/** All of them in a part of the window, and the field in use when it saves only as it is left. */
export function allTyped(root: ParentNode) {
  const list = allIn(root, FIELDS), now = document.activeElement as HTMLInputElement | null;
  if (now && root.contains(now) && typed.has(now) && !selfSaving.has(now) && !list.includes(now) && now.matches(ONE) && !now.matches(SEEKS) && now.value.trim()) list.push(now);
  return list;
}

/** The first field with typed text that is not saved. `where` is another set of fields than the page's own forms. */
export const unsaved = (where = `.main ${FIELDS}`) => typedIn(document, where);
/** The same in every form that is there: also in a window over the page, and in the menu. */
export const anywhere = () => typedIn(document, FIELDS);
/** This part of a page has some, also while the page is not the one that shows. */
export const words = (root: Element) => !!typedIn(root, FIELDS);

/** True, with that field shown and a short line said, when the page holds typed text, or this part of it: the button that opened a form asks before it shuts it. */
export function stay(root?: ParentNode): boolean {
  const el = root ? typedIn(root, FIELDS) : unsaved();
  if (!el) return false;
  reach(el);
  undo.problem = "Not saved yet";
  return true;
}
let told: { el: Element; words: string } | undefined; // this field with these words he was told of already. Another window with the same words says it again
/** A press on the dark ground beside a window that holds typed words: the first one keeps it open and says so, the second closes it. */
export function beside(e: MouseEvent): boolean {
  const back = e.target as Element;
  if (!back.matches?.(".scrim")) return false;
  const el = typedIn(back.matches("button") ? back.parentElement! : back, FIELDS);
  if (!el || (told?.el === el && told.words === el.value)) { if (told) undo.problem = ""; told = undefined; return false; }
  told = { el, words: el.value };
  reach(el);
  undo.problem = "Not saved yet. Press beside it once more to close it anyway.";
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
