// Marks the found words on the page (CSS Custom Highlight API, styled in app.css) and keeps them there while the page draws itself
// anew. The search bar holds its marks as long as it is open, Settings and PC as long as words stand in "Find". Text inside inputs is not marked.
import { fold } from "$lib/search-text";

/** Where the words stand in the text under `root`. `each`: every word by itself; else the whole phrase, and its words when it is nowhere. */
function places(root: Element, q: string, each: boolean): Range[] {
  const phrase = fold(q.trim()), words = phrase.split(/\s+/);
  const look = (list: string[]) => {
    const out: Range[] = [];
    const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    for (let t = walk.nextNode() as Text | null; t; t = walk.nextNode() as Text | null) {
      const low = fold(t.data);
      for (const n of list) for (let at = low.indexOf(n); at >= 0; at = low.indexOf(n, at + n.length)) {
        const r = new Range();
        r.setStart(t, at);
        r.setEnd(t, at + n.length);
        if (r.getClientRects().length) out.push(r); // hidden text has no box
      }
    }
    return out;
  };
  if (!phrase) return [];
  if (each) return look(words);
  const whole = look([phrase]);
  return whole.length || words.length < 2 ? whole : look(words.filter((w) => w.length > 2));
}

export class Marks {
  #name: string; #each: boolean;
  #q = ""; #till = 0; #at: Element | null = null;
  #wait: ReturnType<typeof setTimeout> | undefined;
  #seen: MutationObserver | undefined;
  constructor(name: "find" | "seek", each = false) { this.#name = name; this.#each = each; }

  /** Marks these words until `stop`, also after the page has read its data. `go`: the page moves to the first one, once it is there. */
  set(q: string, go = false) {
    if (!q.trim()) return this.stop();
    this.#q = q;
    if (go) { this.#till = performance.now() + 2500; this.#at = null; }
    this.#seen ??= new MutationObserver(() => { this.#wait ??= setTimeout(this.#draw, 120); });
    this.#seen.observe(document.body, { childList: true, characterData: true, subtree: true, attributeFilter: ["open", "data-out"] });
    this.#draw();
  }
  stop() {
    clearTimeout(this.#wait);
    this.#wait = undefined;
    this.#seen?.disconnect();
    CSS.highlights.delete(this.#name);
  }
  #draw = () => {
    clearTimeout(this.#wait);
    this.#wait = undefined;
    const root = document.querySelector("[data-found]") ?? document.querySelector(".main .page"); // a list that lies open over the page
    const all = root ? places(root, this.#q, this.#each) : [];
    if (!all.length) return void CSS.highlights.delete(this.#name);
    CSS.highlights.set(this.#name, new Highlight(...all));
    if (performance.now() > this.#till || this.#at?.isConnected) return;
    const at = (this.#at = all[0].startContainer.parentElement);
    for (let d = at?.closest("details"); d; d = d.parentElement?.closest("details")) d.open = true; // it may stand behind a line that opens
    at?.scrollIntoView({ block: "center", behavior: "smooth" });
  };
}

// The words of a line that Jarvis or a list opened, with no bar over the page: they go with the page, or with Escape.
const line = new Marks("find");
export const findOnPage = (q: string) => line.set(q, true);
export const clearFind = () => line.stop();

/** The same for a line inside a text box, where nothing can be marked: the cursor goes in front of it, and nothing is selected, so a key press never replaces it. */
export function cursorAt(line: string) {
  let tries = 0;
  const go = () => {
    if (document.activeElement?.matches("input, textarea")) return; // he is already typing somewhere
    const t = [...document.querySelectorAll<HTMLTextAreaElement>("main textarea, [role=dialog] textarea")].find((x) => !x.disabled && x.value.includes(line));
    if (!t) { if (++tries < 14) setTimeout(go, 150); return; }
    const i = t.value.indexOf(line);
    t.setSelectionRange(i, i);
    t.focus(); // this scrolls to the cursor
  };
  go();
}
