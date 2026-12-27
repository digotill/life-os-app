// Page changes. The page that leaves gets pale where it stands and stays until the next one is built, then the new page itself glides in
// from as pale: no picture of a page is taken, and the window is never empty. Motion is always on: the user asked for no reduce-motion setting, Windows' one included.
import { navigating } from "$app/state";
import { moves } from "./calm";
import { growing, clearGrow } from "./shell/grow";
import { halfOf, windowSize } from "./shell/half-place";
import { moveOf, GROW, LEAVE, STILL } from "./shell/moves";

/** How the main pane changes. The moves are in shell/moves.ts, one for each menu mode.
    fade: plain. area: the accent spills from the clicked tab. The rest are each area's sub-page move.
    A pressed card with data-grow grows into the page instead (shell/grow.ts). */
export type Fx = "fade" | "area" | "slide" | "morph" | "stack" | "breath" | "circle" | "ink" | "still";
export type From = { back?: boolean; x?: number; y?: number; rect?: DOMRect; /** false: this swap never folds back into a card, a tab press for one */ fold?: boolean; /** the new page starts to move after this, such as its pictures */ ready?: Promise<unknown> };

let n = 0;
let running: { finished: Promise<void>; skip: () => void } | undefined;
let stands = false; // the new page of the running change is there
let move: Move | undefined; // of the page: on its way out, then of the new one on its way in
/** What a page on its way in can look like, and what it is at rest. Only what differs is held: with opacity and transform alone the
    browser's compositor plays the fade, so it goes on while the next page is built. */
const REST = { transform: "none", clipPath: "none", filter: "none", backgroundColor: "rgba(0, 0, 0, 0)" } as const;
let top = 0;
/** How far the page was scrolled when the last swap started. Once the new page is built it is too late to ask: a short page holds less. */
export const leftAt = () => top;
/** Resolves once the running page swap has ended, at once when there is none. Big renders wait for it. */
export const swapDone = (): Promise<unknown> => running?.finished ?? Promise.resolve();
/** After the running page change, in an idle moment. A new page builds what is out of sight then, so the change stays smooth.
    When the next tab was pressed before that moment came, it waits for that change too: a page on its way out builds nothing more. */
export async function afterSwap() {
  do { await swapDone(); await new Promise((r) => requestIdleCallback(r, { timeout: 200 })); } while (running || navigating.to);
}
/** Ends the running page change: the new page stands at once. */
export const endSwap = () => running?.skip();

/** What a move is made of over a wallpaper: the page itself, and the wallpaper that lies over it (look/Backdrop.svelte) in place of a page that
    fades. For the eye it is the same, but glass in a page that is half clear, cut or filtered sees nothing behind it, and would blink. */
type Move = Pick<Animation, "cancel" | "finish" | "pause" | "play"> & { finished: Promise<unknown> };
function goes(stage: HTMLElement, lid: HTMLElement | null, frames: Keyframe[], o: KeyframeAnimationOptions): Move {
  if (!lid) return stage.animate(frames, o);
  const cut = frames.some((f) => f.clipPath || f.filter), all = cut ? [{ opacity: 0, transform: "translateY(10px)" }, { opacity: 1, transform: "none" }] : frames;
  const both = [stage.animate(all.map(({ opacity: _, ...f }) => (Object.keys(f).some((k) => k !== "offset" && k !== "easing") ? f : { ...f, transform: "none" })), o), lid.animate(all.map((f) => ({ visibility: "visible", opacity: 1 - Number(f.opacity ?? 1), ...(f.offset === undefined ? {} : { offset: f.offset }), ...(f.easing ? { easing: f.easing } : {}) })), o)];
  const each = (k: "cancel" | "finish" | "pause" | "play") => () => both.forEach((a) => a[k]());
  return { cancel: each("cancel"), finish: each("finish"), pause: each("pause"), play: each("play"), finished: both[1].finished };
}

/** After the next picture of the window. A window that is not seen draws none, so not longer than 60 ms. */
export const drawn = () => new Promise<void>((r) => { requestAnimationFrame(() => setTimeout(r)); setTimeout(r, 60); });

/** Swaps the page around `update` with effect `fx`, from the click point or tab. The last click wins: a second swap
    goes on from where the page of the running one is. */
export function swap(update: () => unknown, fx: Fx = "fade", from: From = {}) {
  const stage = document.querySelector<HTMLElement>(".stage"), main = document.querySelector<HTMLElement>(".main"), root = document.documentElement;
  if (!stage || !main) return void update();
  const box = { left: stage.offsetLeft, top: 0, width: stage.offsetWidth, height: stage.offsetHeight }; // where it rests, also when it is on its way
  const half = halfOf(main), x = from.x ?? (half ? half.x + (half.w * half.z) / 2 : box.left + box.width / 2), y = from.y ?? 0, me = ++n;
  // A half is smaller than its page: the move is told in the page's own px.
  const X = half ? (x - half.x) / half.z : x, Y = half ? (y - half.y) / half.z : y, tab = from.rect && half ? new DOMRect((from.rect.x - half.x) / half.z, (from.rect.y - half.y) / half.z, from.rect.width / half.z, from.rect.height / half.z) : from.rect;
  const side = !!stage.closest(".side"), room = half ? { left: 0, top: 0, width: half.w, height: half.h } : box;
  top = main.scrollTop;
  const card = growing(from.fold !== false);
  root.dataset.vt = card.may ? "grow" : fx;
  delete root.dataset.stands;
  const lid = card.may ? null : document.querySelector<HTMLElement>(".room > .lid");
  if (lid) lid.style.clipPath = half ? `inset(${half.y}px ${windowSize().w - half.x - half.w * half.z}px 0 ${half.x}px)` : "";
  // The accent runs from the press on, beside the page: it moves while the next page is still being built.
  if (fx === "area" && !card.may) spill(x, y);
  if (!running || stands) { // else it is on its way out already
    const now = getComputedStyle(stage), look = { opacity: lid ? String(1 - Number(getComputedStyle(lid).visibility === "visible" ? getComputedStyle(lid).opacity : 0)) : now.opacity, ...Object.fromEntries(Object.entries(REST).map(([k]) => [k, now[k as keyof typeof REST]]).filter(([k, v]) => v !== REST[k as keyof typeof REST])) };
    const before = move;
    move = goes(stage, lid, [look, { ...look, opacity: card.may ? 0 : Math.min(+look.opacity, STILL) }], { duration: LEAVE, fill: "both" });
    before?.cancel();
  }
  stands = false;
  let all: Move[] = [], skipped = false, end!: () => void;
  running = { finished: new Promise((r) => (end = r)), skip: () => { skipped = true; for (const a of all) a.finish(); } };
  void (async () => {
    try {
      await drawn();
      card.start();
      await update();
      if (me !== n) return;
      stands = true;
      move?.cancel(); // the new page is measured where it rests
      const grown = card.land(), m = grown ? GROW : moveOf(fx, { side, back: !!from.back, box: room, x: X, y: Y, rect: tab });
      if (!grown) root.dataset.vt = fx;
      if (!grown && fx === "area" && card.may) spill(x, y); // the card could not grow after all
      move = goes(stage, grown ? null : lid, m.frames, { duration: m.ms, easing: m.ease, fill: "both" });
      all = [move, ...(grown ?? [])];
      if (from.ready && !skipped) {
        for (const a of all) a.pause();
        await from.ready;
        if (me !== n) return;
        for (const a of all) a.play();
      }
      root.dataset.stands = "";
      moves(running!.finished); // an answer from Rust waits until it is over
      if (skipped) for (const a of all) a.finish();
      await Promise.all(all.map((a) => a.finished)).catch(() => {}); // cancelled: the next change took over
    } finally {
      end();
      if (me === n) {
        move?.cancel();
        move = running = undefined;
        stands = false;
        delete root.dataset.vt; delete root.dataset.stands;
        clearGrow();
      }
    }
  })();
}

let spilt: Animation | undefined;
/** The accent spills out of the tab as a squashed blob. Only transform and opacity, so it runs while the page is built. */
function spill(x: number, y: number) {
  const s = document.querySelector<HTMLElement>(".spill");
  if (!s) return;
  const { w, h } = windowSize(), r = Math.hypot(Math.max(x, w - x), Math.max(y, h - y)) / 200; // it covers the window at this scale
  spilt?.cancel(); // held here: to ask for the animations of a part has the whole page worked out first
  Object.assign(s.style, { left: `${Math.round(x) - 200}px`, top: `${Math.round(y) - 200}px`, visibility: "visible" });
  const easing = "cubic-bezier(0.22, 1, 0.36, 1)";
  const a = spilt = s.animate([{ transform: "scale(0.08, 0.05)", opacity: 0.55, easing }, { opacity: 0.22, offset: 0.45, easing }, { transform: `scale(${r})`, opacity: 0 }], 430);
  // Its place goes too: the warm-up (lib/warm.ts) shows it once more, in its own corner, and a place left here put it in the middle of the page.
  a.onfinish = () => { s.removeAttribute("style"); if (spilt === a) spilt = undefined; };
}
