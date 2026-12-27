// Autocorrect and spell check for every free-text field: textareas, and inputs marked data-prose.
// A textarea marked data-plain (code) is left alone, as are names, searches, links and numbers.
import { prefs } from "$lib/prefs.svelte";
import { fixAt, fixTyped } from "./autocorrect";
import { acceptPortuguese, his, isHis, knowNames, readHis } from "./spelling";

export type Field = HTMLTextAreaElement | HTMLInputElement;
/** What is known of the text in one field: the words he took back, left alone from then on, and the last corrections with the text
 *  and the caret before each. Another text in the same field starts anew, an emptied one too. */
type Text = { value: string; left: Set<string>; done: { before: string; caret: number; word: string }[] };

const prose = (t: EventTarget | null): t is Field =>
  t instanceof HTMLTextAreaElement ? !("plain" in t.dataset) : t instanceof HTMLInputElement && "prose" in t.dataset;

/** One edit that Ctrl+Z takes back. The caret, or what is picked, stays where it was in the words. False when the field has no room. */
export function put(el: Field, from: number, word: string, to: string): boolean {
  const more = to.length - word.length, start = el.selectionStart!, end = el.selectionEnd!;
  if (el.value.slice(from, from + word.length) !== word || (el.maxLength >= 0 && el.value.length + more > el.maxLength)) return false;
  const moved = (n: number) => (n <= from ? n : n < from + word.length ? Math.min(n, from + to.length) : n + more);
  el.setSelectionRange(from, from + word.length);
  document.execCommand("insertText", false, to);
  el.setSelectionRange(moved(start), moved(end));
  return true;
}

/** Starts watching, for the whole window. Returns the stop. */
export function watchTyping(): () => void {
  document.documentElement.spellcheck = false; // only prose fields get red lines, turned on at focus
  const texts = new WeakMap<Field, Text>();
  /** The word being typed: no sign has ended it yet. */
  let open: { el: Field; end: number; value: string } | null = null;

  function textOf(el: Field): Text {
    let t = texts.get(el);
    if (!t) texts.set(el, (t = { value: el.value, left: new Set(), done: [] }));
    return t;
  }

  function correct(el: Field, hit: ReturnType<typeof fixAt>) {
    open = null;
    if (!hit || !prefs.autocorrect || isHis(hit.word)) return;
    const t = textOf(el), word = hit.word.toLowerCase(), before = el.value, caret = el.selectionEnd!;
    if (t.left.has(word) || !put(el, hit.from, hit.word, hit.fix)) return;
    t.done = [...t.done.slice(-19), { before, caret, word }];
  }
  /** The field is left: its last word gets no sign after it. Only while the field still has the focus, an edit later would take it back. */
  function leave() {
    if (open && open.el === document.activeElement && open.el.value === open.value) correct(open.el, fixAt(open.value, open.end, his.pairs));
    open = null;
  }

  function focusin(e: FocusEvent) {
    const el = e.target;
    if (!prose(el)) return;
    el.spellcheck = true;
    readHis();
    knowNames();
    acceptPortuguese(el.value);
  }

  function input(e: Event) {
    const el = e.target, ev = e as InputEvent;
    if (!prose(el) || ev.isComposing) return;
    const at = el.selectionStart ?? 0, t = textOf(el), value = (t.value = el.value);
    acceptPortuguese(value.slice(Math.max(0, at - 80), at));
    if (!value) t.left.clear();
    open = null;
    if (ev.inputType === "historyUndo") {
      const i = t.done.findLastIndex((d) => d.before === value);
      if (i < 0) return;
      t.left.add(t.done[i].word);
      el.setSelectionRange(t.done[i].caret, t.done[i].caret); // the browser would pick the word
      t.done.length = i;
      return;
    }
    if (at !== el.selectionEnd) return;
    if (ev.inputType === "insertText" && /^[\p{L}'’]$/u.test(ev.data ?? "")) open = { el, end: at, value };
    // After this event: an edit made inside it is refused.
    else if (/^insert(LineBreak|Paragraph)$/.test(ev.inputType) || (ev.inputType === "insertText" && ev.data?.length === 1)) queueMicrotask(() => { if (el.value === value && el.selectionStart === at) correct(el, fixTyped(value, at, his.pairs)); });
  }

  function keydown(e: KeyboardEvent) {
    const el = e.target;
    if (!prose(el) || e.isComposing) return;
    if (texts.get(el)?.value !== el.value) texts.delete(el); // the page put another text in it, such as the next note
    if (e.key === "Escape") open = null;
    if (e.key === "Tab") leave();
    // Enter may save or send at once, and then no sign follows. In a big box it only breaks the line.
    if (e.key === "Enter" && (el instanceof HTMLInputElement || el.rows === 1 || e.ctrlKey)) correct(el, fixAt(el.value, el.selectionStart ?? 0, his.pairs));
  }
  const press = (e: PointerEvent) => { if (open && e.target !== open.el && !(e.target as Element).closest?.(".selmenu")) leave(); };

  document.addEventListener("focusin", focusin);
  document.addEventListener("input", input);
  window.addEventListener("keydown", keydown, true);
  window.addEventListener("pointerdown", press, true);
  return () => {
    document.removeEventListener("focusin", focusin);
    document.removeEventListener("input", input);
    window.removeEventListener("keydown", keydown, true);
    window.removeEventListener("pointerdown", press, true);
  };
}
