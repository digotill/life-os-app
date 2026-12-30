// Page changes. The page that leaves gets pale where it stands and stays until the next one is built, then the new page itself glides in
// from as pale: no picture of a page is taken, and the window is never empty. Motion is always on: the user asked for no reduce-motion setting, Windows' one included.
import { navigating } from "$app/state";
import { moves } from "./calm";
import { steady } from "./evenly";
import { growing, clearGrow } from "./shell/grow";
import { halfOf, windowSize } from "./shell/half-place";
import { DRIFT, GROW, LEAVE, STILL, leaveOf, moveOf } from "./shell/moves";

/** How the main pane changes. The moves are in shell/moves.ts, one for each menu mode.
    fade: plain. area: the accent spills from the clicked tab. The rest are each area's sub-page move.
    A pressed card with data-grow grows into the page instead (shell/grow.ts). */
export type Fx = "fade" | "area" | "slide" | "morph" | "stack" | "breath" | "circle" | "still";
export type From = { back?: boolean; x?: number; y?: number; rect?: DOMRect; /** false: this swap never folds back into a card, a tab press for one */ fold?: boolean; /** the new page starts to move after this, such as its pictures */ ready?: Promise<unknown> };

/** So many ms the new page may stand pale until its pictures come evenly. The user wants it to go at once: a page that is still busy then goes all the same. */
const MOST = 160;
let n = 0;
let running: { finished: Promise<void>; skip: () => void } | undefined;
let stands = false; // the new page of the running change is there
let late: ReturnType<typeof setTimeout> | undefined;
/** The pages with a wall of pictures. While they come in, a quiet place stands for each picture: none of them is drawn for the move, so the move
    waits for none and never stops for one. They fade in once it has ended (data-coming in app.css). */
const PICTURES = /^\/(media|games)(\/|$)/;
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
/** Does a page change run, from the press until the new page stands? What draws by itself (a stage, a map, a body) keeps its last picture then:
    its loop asks this first, and only asks for its next frame. */
export const moving = () => !!running;
/** Runs what is heavy once no page moves: at once when none does. What it gives calls it off. */
export function whenStill(run: () => void): () => void {
  let off = false;
  void (async () => { while (running) await running.finished; if (!off) run(); })();
  return () => { off = true; };
}
/** Ends the running page change: the new page stands at once. */
export const endSwap = () => running?.skip();

/** `way`, only so far. */
const part = (way: string, n: number) => way.replace(/-?[\d.]+/, (d) => String(+d * n));
/** What a move is made of over a wallpaper: the page itself, and the wallpaper that lies over it (look/Backdrop.svelte) in place of a page that
    fades. For the eye it is the same, but glass in a page that is half clear, cut or filtered sees nothing behind it, and would blink. */
type Move = Pick<Animation, "cancel" | "finish" | "pause" | "play"> & { finished: Promise<unknown>; /** the way back of what stands still in it */ still?: (e: HTMLElement) => void };
function goes(stage: HTMLElement, lid: HTMLElement | null, frames: Keyframe[], o: KeyframeAnimationOptions): Move {
  if (!lid) return stage.animate(frames, o);
  const cut = frames.some((f) => f.clipPath || f.filter), all = cut ? [{ opacity: 0, transform: "translateY(10px)" }, { opacity: 1, transform: "none" }] : frames;
  const lead = stage.animate(all.map(({ opacity: _, ...f }) => (Object.keys(f).some((k) => k !== "offset" && k !== "easing") ? f : { ...f, transform: "none" })), o);
  const each = [lead, lid.animate(all.map((f) => ({ visibility: "visible", opacity: 1 - Number(f.opacity ?? 1), ...(f.offset === undefined ? {} : { offset: f.offset }), ...(f.easing ? { easing: f.easing } : {}) })), o)];
  const run = (k: "cancel" | "finish" | "pause" | "play") => () => each.forEach((a) => a[k]());
  const had = new Set<HTMLElement>();
  const still = (e: HTMLElement) => {
    if (had.has(e)) return; // two moves on one part, and the compositor plays neither: on Apps the wallpaper went along with the page while the next one was built
    if (all.every((f) => (f.transform ?? "none") === "none")) return;
    had.add(e);
    e.style.transformOrigin = `${stage.offsetWidth / 2}px ${stage.offsetHeight / 2}px`;
    const a = e.animate(all.map((f) => ({ transform: backOf(f.transform), ...(f.offset === undefined ? {} : { offset: f.offset }), ...(f.easing ? { easing: f.easing } : {}) }) as Keyframe), o);
    if (lead.playState === "paused") a.pause();
    if (lead.startTime === null) a.currentTime = lead.currentTime; else a.startTime = lead.startTime;
    each.push(a);
  };
  for (const e of stage.querySelectorAll<HTMLElement>(".wall-in > div")) still(e);
  return { cancel: run("cancel"), finish: run("finish"), pause: run("pause"), play: run("play"), finished: each[1].finished, still };
}
/** What takes a transform back. */
export const backOf = (t: Keyframe["transform"]) => (!t || t === "none" ? "none" : new DOMMatrix(String(t)).inverse().toString());
/** A strip of the wallpaper lies in the page, under its search (look/Backdrop.svelte), and must not go along when the page moves: it is moved
    back by as much, by the same clock. Also for one that comes while the page is on its way. */
export const standStill = (e: HTMLElement) => move?.still?.(e);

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
  const wall = document.querySelector<HTMLElement>(".room > .lid"), lid = card.may ? null : wall;
  if (wall) wall.style.clipPath = half ? `inset(${half.y}px ${windowSize().w - half.x - half.w * half.z}px 0 ${half.x}px)` : "";
  if (!running || stands) { // else it is on its way out already
    const now = getComputedStyle(stage), look = { opacity: String(Number(now.opacity) * (1 - Number(wall && getComputedStyle(wall).visibility === "visible" ? getComputedStyle(wall).opacity : 0))), ...Object.fromEntries(Object.entries(REST).map(([k]) => [k, now[k as keyof typeof REST]]).filter(([k, v]) => v !== REST[k as keyof typeof REST])) };
    const before = move;
    const pale = { ...look, opacity: card.may ? 0 : Math.min(+look.opacity, STILL) }, way = leaveOf(fx, { side, back: !!from.back });
    // It goes on its way with the press and is under way for as long as the next page takes. One that is half way in already only fades.
    move = card.may || look.transform || look.clipPath || way === "none" ? goes(stage, lid, [look, pale], { duration: LEAVE, fill: "both" })
      : goes(stage, lid, [{ ...look, transform: "none" }, { ...pale, offset: LEAVE / DRIFT, transform: part(way, 0.45) }, { ...pale, transform: way }], { duration: DRIFT, fill: "both" });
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
      clearTimeout(late);
      // Back in its card: the wall behind it was seen a moment ago, so it stands at once and does not fade in a second time.
      if (PICTURES.test(location.pathname) && (!grown || card.opens)) root.dataset.coming = grown ? "grow" : ""; else delete root.dataset.coming;
      move = goes(stage, grown ? null : lid, m.frames, { duration: m.ms, easing: m.ease, fill: "both" });
      all = [move, ...(grown ?? [])];
      if (!skipped) { // it stands pale in its first place until it is drawn: then the way in has no stop
        for (const a of all) a.pause();
        await from.ready;
        await steady(MOST);
        if (me !== n) return;
        // A page that was half clear is drawn anew, row by row, as soon as it is whole: 50 ms just after the title had closed. So under a picture
        // that flies the wallpaper fades and not the page. That picture goes first, over a page that is still quite clear: it would wait until the page is drawn.
        const under = grown && wall && root.dataset.grow === "picture" ? move : undefined;
        for (const a of all) if (a !== under) a.play();
        if (under) {
          root.dataset.stands = "";
          await drawn();
          if (me !== n) return;
          move = all[0] = goes(stage, wall, m.frames, { duration: m.ms, easing: m.ease, fill: "both" });
          under.cancel();
        }
        if (!grown && fx === "area") spill(x, y, m); // together with the page: it stopped several times while a page was drawn for the first time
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
        if (root.dataset.coming !== undefined) { root.dataset.coming = root.dataset.coming === "grow" ? "large" : "in"; late = setTimeout(() => delete root.dataset.coming, 600); }
        clearGrow();
      }
    }
  })();
}

let spilt: Animation | undefined;
/** The accent spills out of the tab as a squashed blob. Only transform and opacity, and it starts with the new page. */
function spill(x: number, y: number, page: { frames: Keyframe[]; ms: number; ease: string }) {
  const s = document.querySelector<HTMLElement>(".spill");
  if (!s) return;
  const { w, h } = windowSize(), r = Math.hypot(Math.max(x, w - x), Math.max(y, h - y)) / 200; // it covers the window at this scale
  spilt?.cancel(); // held here: to ask for the animations of a part has the whole page worked out first
  Object.assign(s.style, { left: `${Math.round(x) - 200}px`, top: `${Math.round(y) - 200}px`, visibility: "visible" });
  const easing = "cubic-bezier(0.22, 1, 0.36, 1)";
  const way = [{ transform: "scale(0.08, 0.05)", opacity: 0.55, easing }, { opacity: 0.22, offset: 0.45, easing }, { transform: `scale(${r})`, opacity: 0 }];
  const a = spilt = s.animate(way, 430);
  // Under the finished glass of the menu once more, as pale as the lid over the page makes the other one, for as long as that glass shows.
  const under = document.querySelector<HTMLElement>(".chrome > .under"), blob = under?.firstElementChild as HTMLElement | undefined;
  if (under && blob) {
    Object.assign(blob.style, { left: `${Math.round(x) - 200 - under.parentElement!.offsetLeft}px`, top: `${Math.round(y) - 200 - under.parentElement!.offsetTop}px` });
    under.animate(page.frames.map(({ opacity, offset, easing: e }) => ({ visibility: "visible", opacity: opacity ?? 1, ...(offset === undefined ? {} : { offset }), ...(e ? { easing: e } : {}) }) as Keyframe), { duration: page.ms, easing: page.ease });
    blob.animate(way, 430);
  }
  // Its place goes too: the warm-up (lib/warm.ts) shows it once more, in its own corner, and a place left here put it in the middle of the page.
  a.onfinish = () => { s.removeAttribute("style"); if (spilt === a) spilt = undefined; };
}
