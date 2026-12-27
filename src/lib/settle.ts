// Late text settles: the letters of a word are mixed up, then fall into place from left to right.
// Letters only change places inside their own word, so every word keeps its width and nothing moves.
const MS = 340, STEP = 45, MOST = 140;
// Numbers count up on their own (count.ts); fields, live messages and drawings are left alone.
const SKIP = ".stat-value, .big, svg, input, textarea, [contenteditable], .cm-editor, .sr, [role=alert], [role=status], [data-skel]";

/** `text` with its first `share` (0 to 1) right and the letters after that mixed inside their word. Digits and marks stay. */
export function mixed(text: string, share: number, rnd: () => number = Math.random): string {
  const cut = Math.floor(text.length * share);
  return text.replace(/[\p{L}\p{M}]{2,}/gu, (w, at: number) => {
    const keep = Math.max(0, cut - at);
    if (keep >= w.length) return w;
    const rest = [...w.slice(keep)];
    for (let i = rest.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [rest[i], rest[j]] = [rest[j], rest[i]]; }
    return w.slice(0, keep) + rest.join("");
  });
}

/** The text nodes under `root` that can settle. */
export function textsOf(root: Element): Text[] {
  const out: Text[] = [];
  const w = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  for (let n = w.nextNode() as Text | null; n; n = w.nextNode() as Text | null) if (/\p{L}{2}/u.test(n.data) && !n.parentElement?.closest(SKIP)) out.push(n);
  return out;
}

/** Settles the text under `root` that is not in `old`. It edits only the text nodes, so Svelte keeps its own references,
    and a node Svelte writes to meanwhile is let go. While a text is mixed, screen readers do not get its element. */
export function settle(root: Element, old?: Set<Text>) {
  if (document.documentElement.dataset.vt) return; // on a page that is still coming in, the text just shows: mixing it draws the moving page again and again
  const all = textsOf(root).filter((n) => !old?.has(n) && !n.parentElement!.contains(document.activeElement)).slice(0, MOST); // shortcut: a very long list settles its first 140 texts only
  if (!all.length) return;
  let live = all.map((node) => {
    const el = node.parentElement!, hide = !el.hasAttribute("aria-hidden");
    if (hide) el.setAttribute("aria-hidden", "true");
    return { node, to: node.data, shown: (node.data = mixed(node.data, 0)), end: () => { if (hide) el.removeAttribute("aria-hidden"); } };
  });
  const t0 = performance.now();
  let last = t0;
  const step = (now: number) => {
    if (now - last >= STEP) {
      last = now;
      const share = Math.min(1, (now - t0) / MS);
      live = live.filter((x) => {
        if (x.node.data !== x.shown) return x.end(); // Svelte wrote a newer text
        x.node.data = x.shown = mixed(x.to, share);
        return share < 1 || x.end();
      });
    }
    if (live.length) requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
}
