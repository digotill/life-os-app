// Big numbers count up. Any `.stat-value` or `.big` that appears counts from 0 to its text, once: on a later visit the same
// number stands at once. One that changes in place counts from where it showed. It edits only the text nodes' data, so Svelte keeps its own references.
// Numbers that change each second say how in `data-count` on a parent: "beat" counts in a few steps, "still" stands at once.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtNum } from "./fmt.ts";

const SEL = ".stat-value, .big";
const NUM = /\d[\d,]*(?:\.\d+)?/g;
const MS = 450, BEAT = 1000 / 15;

const runs = new WeakMap<Text, () => void>(); // stops the count that runs
const frame = (f: () => void) => { const id = requestAnimationFrame(f); return () => cancelAnimationFrame(id); };
const beat = (f: () => void) => { const id = setTimeout(f, BEAT); return () => clearTimeout(id); };
const told = new Set<string>();
/** True the first time a page shows this number. */
export const isNew = (page: string, text: string) => { const k = `${page} ${text}`; return !told.has(k) && !!told.add(k); };
const ease = (t: number) => 1 - (1 - t) ** 3;

/** The text with every number swapped for `at(from, to)`, keeping separators and decimals. */
export function mix(text: string, from: string[], at: number): string {
  let i = 0;
  return text.replace(NUM, (tok) => {
    const to = Number(tok.replace(/,/g, ""));
    const a = Number((from[i++] ?? "0").replace(/,/g, "")) || 0;
    const dec = tok.split(".")[1]?.length ?? 0;
    const v = a + (to - a) * at;
    return dec || tok.includes(",") ? fmtNum(v, dec) : String(Math.round(v));
  });
}

function run(node: Text, from: string[], page: string, write: (text: string) => void, next = frame) {
  const to = node.data;
  runs.get(node)?.();
  if (!NUM.test(to) || /\d:\d|\b0\d/.test(to)) { NUM.lastIndex = 0; runs.delete(node); return; }
  NUM.lastIndex = 0;
  const fresh = isNew(page, to);
  if (!from.length && !fresh) { runs.delete(node); return; }
  let t0 = performance.now() + 60; // the page swap shows the new page a moment later
  const step = () => {
    if (document.documentElement.dataset.vt !== undefined) { t0 = performance.now(); runs.set(node, next(step)); return; } // it counts once the page stands
    const t = Math.min(1, Math.max(0, (performance.now() - t0) / MS));
    write(t >= 1 ? to : mix(to, from, ease(t)));
    if (t < 1) runs.set(node, next(step));
    else runs.delete(node);
  };
  write(mix(to, from, 0));
  runs.set(node, next(step));
}

function texts(el: Element): Text[] {
  const out: Text[] = [];
  const w = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
  for (let n = w.nextNode(); n; n = w.nextNode()) out.push(n as Text);
  return out;
}

/** Starts watching `root`, which shows the page at `path`. Returns a stop function. */
export function countUp(root: HTMLElement, path = () => location.pathname) {
  // Our own writes are taken out of the records at once, so every record is the page's. Telling them apart by the text
  // is not enough: a fresh 0 looked like the count's own first 0, and the card counted on to the old number.
  // From 42 to 43 is one write, not one for each frame: the same text again would still lay out the page.
  const start = (node: Text, from: string[], next?: typeof frame) => run(node, from, path(), (text) => { if (node.data !== text) { node.data = text; mo.takeRecords(); } }, next);
  let done = new Set<Text>(); // once per batch: after the first start the text is the count's, not the page's
  const once = (node: Text, from: string[], next?: typeof frame) => { if (!done.has(node)) { done.add(node); start(node, from, next); } };
  const added = (n: Node) => {
    if (n.nodeType !== 1) return;
    const el = n as Element;
    const hits = el.matches(SEL) ? [el] : [...el.querySelectorAll(SEL)];
    for (const h of hits) for (const t of texts(h)) once(t, []);
  };
  const mo = new MutationObserver((list) => {
    done = new Set();
    for (const m of list) {
      if (m.type === "childList") { m.addedNodes.forEach(added); continue; }
      const node = m.target as Text;
      const host = node.parentElement?.closest(SEL);
      if (!host || m.oldValue == null || (m.oldValue === node.data && !runs.has(node))) continue;
      const how = host.closest<HTMLElement>("[data-count]")?.dataset.count;
      if (how === "still") { runs.get(node)?.(); runs.delete(node); continue; }
      once(node, m.oldValue.match(NUM) ?? [], how === "beat" ? beat : frame);
    }
  });
  mo.observe(root, { childList: true, subtree: true, characterData: true, characterDataOldValue: true });
  return () => mo.disconnect();
}
