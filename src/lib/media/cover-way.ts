// An album that opens in its page comes out of its cover, and goes back into it. Pictures fly themselves, all that the window shows (spill.ts).
// For an album with words a card grows out of the cover (shell/plate.ts) with its picture on it, and that fades as the words come.
//   const way = new CoverWay();                      as the page starts, `new CoverWay(true)` for words
//   const land = way.leave(name, opens, view);       before the view changes: `view` is what the album shows, when it is the one that goes
//   ...the change, await tick()...  land(view)       with the new view of an album that opens
// One number moves it, 0 is the cover and 1 the open album, so the way back turns from where it is, and so does another press on the cover.
import { here } from "$lib/shell/keep.svelte";
import { onceDrawn } from "$lib/evenly";
import { layPlate, rectOf, round, there } from "$lib/shell/plate";
import { onScreen } from "./fly";
import { built, drawn, flight, MOST, spill } from "./spill";
import { drawn as posed, fit, mixBox, now, part, run, spring, through, type Rect, type Way } from "./unfold";

type Look = [HTMLElement, (x: number) => Keyframe];
type Trip = { name: string; way: Way; /** the plate, now */ at?: () => Rect; end: () => void };
const WORDS = 0.6;
/** The picture on top of a cover, for the plate. It fills the plate at each size, cut and never stretched. */
function skin(cover: HTMLElement | undefined) {
  const pic = cover?.lastElementChild as HTMLElement | null | undefined;
  if (!pic?.offsetWidth) return;
  const e = pic.cloneNode(true) as HTMLElement, size = { width: pic.offsetWidth, height: pic.offsetHeight };
  e.classList.add("art-host");
  Object.assign(e.style, { position: "absolute", inset: "auto", left: "0", top: "0", margin: "0", width: `${size.width}px`, height: `${size.height}px`, rotate: "none", translate: "none", scale: "none", border: "none", boxShadow: "none", transition: "none" });
  for (const i of e.querySelectorAll("img")) { i.loading = "eager"; i.decoding = "sync"; }
  /** `own`: where the plate rests, as the picture lies in its corner. */
  const look = (own: Rect, a: Rect, b: Rect, r: number) => (x: number): Keyframe => {
    const cut = mixBox(a, b, x);
    return { ...posed({ box: fit(cut, size.width / size.height, true), cut, r: r + (24 - r) * x, turn: 0 }, { ...own, ...size }), opacity: there(x) * (1 - part(x, 0.3, 0.85)) };
  };
  return { e, look };
}

export class CoverWay {
  #page = here();
  #words: boolean;
  #trip: Trip | undefined;
  constructor(words = false) { this.#words = words; }

  #cover(name: string) {
    const e = [...(this.#page?.el ?? document).querySelectorAll<HTMLElement>(`[data-album="${CSS.escape(name)}"]`)].find((e) => !e.closest("[data-gone]"));
    return onScreen(e) ? e : undefined;
  }
  #over = (root: HTMLElement) => (this.#page && (!this.#page.never || this.#page.into) ? this.#page.layers : document.body).append(root);
  /** What of the view the window shows. */
  #area(view: HTMLElement): Rect {
    const r = view.getBoundingClientRect(), top = Math.max(r.top, 0) - 8;
    return { left: r.left - 12, top, width: r.width + 24, height: Math.max(80, Math.min(r.bottom + 12, innerHeight - 12) - top) };
  }
  #start(t: Trip) {
    const off = this.#page?.leaves(t.end) ?? (() => {}), end = t.end;
    let done = false;
    t.end = () => { if (done) return; done = true; off(); end(); if (this.#trip === t) this.#trip = undefined; };
    t.way.runs[0].onfinish = t.end;
    this.#trip = t;
    return () => done;
  }

  leave(name: string, opens: boolean, view?: HTMLElement): (view?: HTMLElement) => void {
    const was = this.#trip?.name === name ? this.#trip : undefined, n = was ? now(was.way) : { x: opens ? 0 : 1, v: 0 }, at = was?.at?.();
    const cover = this.#cover(name), from = cover && rectOf(cover), r = cover ? round(cover.lastElementChild ?? cover, 18) : 18;
    if (opens && !this.#words) { // what still flies back goes on until the pictures of the open album are there
      if (!was) this.#trip?.end();
      return (el) => { if (el) this.#fly(name, el, from); };
    }
    this.#trip?.end();
    const pic = opens && cover ? skin(cover) : undefined; // taken now: the wall is gone when the album stands there
    if (opens) return (el) => { if (el) this.#grow(name, el, from, r, n, at, pic); };
    return this.#words ? this.#shrink(name, view, n, at) : this.#pack(name, view, n);
  }

  /** No cover to come from: it fades in. The page's own glides leave it alone meanwhile (ui/glides.ts). */
  #enters(el: HTMLElement) {
    el.dataset.enters = "";
    return () => { delete el.dataset.enters; };
  }

  // ---- With words ----
  #grow(name: string, el: HTMLElement, cover: Rect | undefined, r: number, { x, v }: { x: number; v: number }, at?: Rect, pic?: ReturnType<typeof skin>) {
    const free = this.#enters(el);
    if (!cover && !at) { el.animate([{ opacity: 0, transform: "none" }, { opacity: 1, transform: "none" }], { duration: 200, easing: "ease-out" }).onfinish = free; return; }
    const own = this.#area(el), a = at ? through(at, own, x) : cover!, s = spring(x, v, 1), { root, plate, parts } = layPlate(own, 24, "1", "card", this.#over);
    if (pic) plate.append(pic.e);
    const runs = run([...parts(a, own, r, (x) => 1 - part(x, WORDS, 0.98)), ...(pic ? [[pic.e, pic.look(own, a, own, r)] as Look] : []), [el, (x) => ({ opacity: part(x, WORDS, 0.98), transform: "none" })]], s);
    if (!at) onceDrawn(runs);
    const way = { spring: s, runs };
    this.#start({ name, way, at: () => mixBox(a, own, now(way).x), end: () => { for (const a of runs) a.cancel(); root.remove(); free(); } });
  }
  #shrink(name: string, view: HTMLElement | undefined, { x, v }: { x: number; v: number }, at?: Rect) {
    const own = view && this.#area(view);
    return () => {
      const cover = this.#cover(name);
      if (!cover || !own) return;
      const to = rectOf(cover), b = at ? through(at, to, 1 - x) : own, pic = skin(cover), r = round(cover.lastElementChild ?? cover, 18), s = spring(x, v, 0), { root, plate, parts } = layPlate(own, 24, "1", "card", this.#over);
      if (pic) plate.append(pic.e);
      const runs = run([...parts(to, b, r, (x) => 1 - part(x, WORDS, 0.98)), ...(pic ? [[pic.e, pic.look(own, to, b, r)] as Look] : []), [cover, (x) => ({ opacity: 1 - there(x) })]], s);
      const way = { spring: s, runs };
      let shift = [0, 0];
      const press = (e: MouseEvent) => { // a press on the plate is a press on its cover
        const p = mixBox(to, b, now(way).x), px = e.clientX - shift[0] - p.left, py = e.clientY - shift[1] - p.top;
        if (!e.detail || now(way).x > WORDS || px < 0 || py < 0 || px > p.width || py > p.height) return;
        e.stopPropagation(); e.preventDefault();
        cover.closest("button")?.click();
      };
      addEventListener("click", press, true);
      const done = this.#start({ name, way, at: () => { const p = mixBox(to, b, now(way).x); return { ...p, left: p.left + shift[0], top: p.top + shift[1] }; }, end: () => { removeEventListener("click", press, true); for (const a of runs) a.cancel(); root.remove(); } });
      this.#follow(cover, to, done, (x, y) => { shift = [x, y]; plate.style.translate = `${x}px ${y}px`; });
    };
  }
  /** The page can scroll meanwhile, and the wall can still come to its place: what flies belongs to its cover. */
  #follow(cover: HTMLElement, start: Rect, done: () => boolean, move: (x: number, y: number) => void) {
    const step = () => {
      if (done() || !cover.isConnected) return;
      const r = cover.getBoundingClientRect();
      move(r.left - start.left, r.top - start.top);
      requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  }

  // ---- With pictures ----
  async #fly(name: string, el: HTMLElement, cover: Rect | undefined) {
    if (!cover) return this.#trip?.end();
    const free = this.#enters(el);
    el.style.opacity = "0";
    const mine = {}; // another press can come while the pictures are fetched
    this.#waits = mine;
    await built(el);
    el.style.opacity = "";
    if (this.#waits !== mine || !el.isConnected) return free();
    const was = this.#trip, { x, v } = was ? now(was.way) : { x: 0, v: 0 };
    was?.end();
    const way = spill(el, cover, spring(x, v, 1));
    this.#start({ name, way, end: () => { for (const a of way.runs) a.cancel(); free(); } });
  }
  #waits: object | undefined;
  #pack(name: string, view: HTMLElement | undefined, { x, v }: { x: number; v: number }) {
    this.#waits = undefined;
    const tiles = [...(view?.querySelectorAll<HTMLElement>(".jw") ?? [])].map((el) => ({ el, own: rectOf(el) })).filter(({ el, own }) => own.top + own.height > 0 && own.top < innerHeight && drawn(el)).slice(0, MOST);
    const copies = tiles.map(({ el, own }) => {
      const e = el.cloneNode(true) as HTMLElement;
      Object.assign(e.style, { position: "absolute", margin: "0", left: `${own.left}px`, top: `${own.top}px`, width: `${own.width}px`, height: `${own.height}px`, flex: "none" });
      for (const i of e.querySelectorAll("img")) { i.loading = "eager"; i.decoding = "sync"; }
      el.style.visibility = "hidden"; // the old view fades on without it
      return e;
    });
    return () => {
      const cover = this.#cover(name);
      if (!cover || !copies.length) return;
      const to = rectOf(cover), root = document.createElement("div");
      Object.assign(root.style, { position: "fixed", inset: "0", zIndex: "1", pointerEvents: "none" });
      root.inert = true;
      root.dataset.gone = "";
      this.#over(root);
      const r = rectOf(root);
      copies.forEach((e, i) => { e.style.left = `${tiles[i].own.left - r.left}px`; e.style.top = `${tiles[i].own.top - r.top}px`; root.prepend(e); }); // the first one on top
      const s = spring(x, v, 0), way = { spring: s, runs: run(copies.map((e, i): [HTMLElement, (x: number) => Keyframe] => [e, (x) => flight(to, tiles[i].own, i, x, copies.length)]), s) };
      const done = this.#start({ name, way, end: () => { for (const a of way.runs) a.cancel(); root.remove(); } });
      this.#follow(cover, to, done, (x, y) => { root.style.translate = `${x}px ${y}px`; });
    };
  }
}
