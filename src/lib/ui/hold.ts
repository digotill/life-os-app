// How tall things were the last time they had their content, kept on this machine, so a loading page holds the exact space.
import { tick } from "svelte";
import { settle } from "$lib/settle";

const KEY = "skel";
const tall: Record<string, number> = (() => { try { return JSON.parse(localStorage.getItem(KEY) ?? "{}"); } catch { return {}; } })();
export const tallOf = (id: string): number => tall[id] ?? 0;
export function noteTall(id: string, h: number) {
  if (!id || h <= 0 || tall[id] === h) return;
  tall[id] = h;
  try { localStorage.setItem(KEY, JSON.stringify(tall)); } catch {}
}

/** For a row of stat cards: `use:hold={{ id: "habits", wait: !loaded }}`. While it waits, the labels stay and the numbers are
    bars (.wait in app.css), so no card says 0 before it knows. The row keeps the height it had last time. */
export function hold(node: HTMLElement, o: { id: string; wait: boolean }) {
  let from = 0;
  const start = () => { from = performance.now(); node.classList.add("wait"); const h = tallOf(o.id); if (h) node.style.minHeight = `${h}px`; };
  if (o.wait) start();
  return {
    update(n: { id: string; wait: boolean }) {
      if (n.wait === o.wait) return;
      o = n;
      if (n.wait) return start();
      node.classList.remove("wait");
      node.style.minHeight = "";
      tick().then(() => {
        noteTall(n.id, node.offsetHeight);
        if (performance.now() - from > 120) node.querySelectorAll(".stat-sub, .foot").forEach((e) => settle(e));
      });
    },
  };
}
