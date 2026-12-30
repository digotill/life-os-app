// A window with words, such as a note, a list or a recipe, opens out of its own card and goes back into it. The card is gone from its
// place then: an empty one, the plate, grows into the window on the spring of unfold.ts, and the words come at 60 % of the way. What is
// pressed and typed meanwhile reaches the window itself, which stands in its place from the first moment.
//   the window: use:grows={id} on a part of it that holds words. Around it: the `.float`, and the `.scrim` over the page.
//   the card:   data-file={id} on its box on the page. With no such card on the screen the window comes as every other one.
//   a picture:  data-pic on its box in both. It flies by itself over the plate, whole all the way, so no empty box stands in between.
// One number says how all of it looks, 0 is the card and 1 the window, so a turn halfway goes on from where it is and with its speed.
// It hears of the way in and out by the events of the window's own transition, whichever that is.
import { onceDrawn } from "$lib/evenly";
import { onScreen } from "$lib/media/fly";
import { between, corners, drawn, fit, mixBox, mixPose, now, part, run, spring, through, type Pose, type Rect, type Way } from "$lib/media/unfold";
import { here } from "./keep.svelte";

type Trip = { card: HTMLElement; a: Rect; b: Rect; way: Way; shift: [number, number]; end: () => void };
const backs = new Set<Trip>(); // on their way into a card

const WORDS = 0.6;
export const rectOf = (e: Element): Rect => { const { left, top, width, height } = e.getBoundingClientRect(); return { left, top, width, height }; };
export const round = (e: Element, else_: number) => parseFloat(getComputedStyle(e).borderTopLeftRadius) || else_;
function box(css: Partial<CSSStyleDeclaration>, name = "") {
  const e = document.createElement("div");
  e.className = name;
  Object.assign(e.style, css);
  return e;
}
/** Where the plate is now, and its number. */
function seen(t: Trip) {
  const { x, v } = now(t.way), r = mixBox(t.a, t.b, x);
  return { x, v, at: { ...r, left: r.left + t.shift[0], top: r.top + t.shift[1] } };
}
/** A style the window's own transition cannot take back while the plate flies. */
const force = (e: HTMLElement, css: Record<string, string>) => {
  for (const [k, v] of Object.entries(css)) e.style.setProperty(k, v, "important");
  return () => { for (const k of Object.keys(css)) e.style.removeProperty(k); };
};
const CLEAR = { background: "transparent", "box-shadow": "none", "border-color": "transparent", "backdrop-filter": "none" };

/** The plate itself, with its rest at `own`. `parts`: how it looks on the way from `a` to `b`, and so near to its card it melts into that. */
export function layPlate(own: Rect, r1: number, zIndex: string, look: string, put: (root: HTMLElement) => void) {
  const root = box({ position: "fixed", inset: "0", zIndex, pointerEvents: "none" });
  root.inert = true;
  root.dataset.gone = "";
  put(root);
  const r = rectOf(root), plate = box({ position: "absolute", left: `${own.left - r.left}px`, top: `${own.top - r.top}px`, width: `${own.width}px`, height: `${own.height}px` });
  const whole: Partial<CSSStyleDeclaration> = { position: "absolute", inset: "0", transformOrigin: "0 0", borderRadius: `${r1}px` };
  const shade = box({ ...whole, boxShadow: "var(--shadow-float)" }), face = box({ ...whole, margin: "0", padding: "0" }, look);
  plate.append(shade, face);
  root.append(plate);
  const parts = (a: Rect, b: Rect, r0: number, most: (x: number) => number = () => 1): Parameters<typeof run>[0] => {
    const pose = (x: number) => between(mixBox(a, b, x), own, 0);
    return [
      [face, (x) => ({ transform: pose(x), clipPath: corners(mixBox(a, b, x), own, r0 + (r1 - r0) * x, 0, 0), opacity: there(x) * most(x) })],
      [shade, (x) => ({ transform: pose(x), opacity: part(x, 0, 0.5) * most(x) })],
    ];
  };
  return { root, plate, parts };
}
/** How much of the plate there is so near to its card: the card has the rest. */
export const there = (x: number) => part(x, 0.015, 0.16);

export function grows(node: HTMLElement, id: string | undefined) {
  const sheet = node.closest<HTMLElement>(".float")!, layer = node.closest<HTMLElement>(".scrim")!, page = here(), had = document.activeElement;
  let me = id, open = false, trip: Trip | undefined, veil: Animation | undefined, card: HTMLElement | undefined;

  /** The card he pressed, when it is still this one's. Else the first of its cards that shows. */
  function find() {
    if (!me) return;
    const mine = `[data-file="${CSS.escape(me)}"]`, pressed = card?.isConnected ? card : had?.closest<HTMLElement>(mine);
    return pressed?.isConnected && pressed.matches(mine) ? pressed : [...(page?.el ?? document).querySelectorAll<HTMLElement>(mine)].find(onScreen);
  }
  /** Out of the card, or back into it. */
  function go(opens: boolean) {
    if (open === opens) return;
    open = opens;
    const to = find(), was = trip ?? [...backs].find((t) => t.card === to), from = was && seen(was);
    was?.end();
    if (!to || !onScreen(to)) { veil?.cancel(); return; }
    card = to;
    const free = [force(layer, { ...CLEAR, opacity: "1" }), force(sheet, { ...CLEAR, transform: "none", opacity: "1" })];
    const own = rectOf(sheet), place = rectOf(to), x = from?.x ?? (opens ? 0 : 1);
    // The end it goes to is where that is now. The other one is chosen so that it goes on from where it is.
    const a = opens && from ? through(from.at, own, x) : place, b = !opens && from ? through(from.at, place, 1 - x) : own;
    const s = spring(x, from?.v ?? 0, opens ? 1 : 0), r0 = round(to, 18), r1 = round(sheet, 24);

    const mine = !layer.matches(".clear"); // a window with a ground of its own keeps that one: two of them made the page black
    const { root, plate, parts: plates } = layPlate(own, r1, opens && !mine ? "0" : getComputedStyle(layer).zIndex, "float", (root) => (opens && !mine ? sheet : layer).before(root)); // over the window's own ground, or that darkens the plate too
    // A blur over the light ground of the window went past white and turned blue while it moved: there the plate is flat until it stands.
    if (!mine && document.documentElement.dataset.scheme !== "dark") Object.assign((plate.lastElementChild as HTMLElement).style, { background: "var(--glass-solid)", backdropFilter: "none" });
    const ground = box({ position: "absolute", inset: "0", background: "var(--scrim)", boxShadow: "var(--over) var(--scrim)" });
    if (mine) root.prepend(ground);
    veil?.cancel();
    veil = undefined;
    // The words go along with the plate and are as much smaller as it is, both ways the same: none hangs over it and none is stretched. The
    // last part belongs to the lower edge, the others to the upper one.
    const parts = [...sheet.children] as HTMLElement[], foot = parts.length > 1 && parts.at(-1)!.tagName === "FOOTER" ? parts.at(-1) : undefined;
    const words = (w: HTMLElement): ((n: number) => Keyframe) => {
      const e = rectOf(w), left = e.left + e.width / 2 - own.left, top = e.top + e.height / 2 - own.top, low = own.height - top;
      return (n) => {
        const x = Math.max(WORDS, n), r = mixBox(a, b, x), k = r.width / own.width;
        const dx = r.left + left * k - own.left - left, dy = (w === foot ? r.top + r.height - low * k : r.top + top * k) - own.top - top;
        return { opacity: part(x, WORDS, 0.98) ** 2, transform: `translate(${dx.toFixed(2)}px, ${dy.toFixed(2)}px) scale(${k.toFixed(4)})` };
      };
    };
    /** The picture of the card on its way to its place in the window, a copy: the window cuts off what stands outside it. */
    const flies = (w: HTMLElement, pic: HTMLElement): [HTMLElement, (x: number) => Keyframe] => {
      const rest = rectOf(w), copy = w.cloneNode(true) as HTMLElement, at = rectOf(pic);
      Object.assign(copy.style, { position: "absolute", margin: "0", left: `${rest.left - own.left}px`, top: `${rest.top - own.top}px`, width: `${rest.width}px`, height: `${rest.height}px` });
      for (const i of copy.querySelectorAll("img")) { i.decoding = "sync"; i.loading = "eager"; }
      plate.append(copy);
      const pose = (cut: Rect, r: number): Pose => ({ box: fit(cut, rest.width / rest.height, true), cut, r, turn: 0 }), p0 = pose(at, round(pic, 0)), p1 = pose(rest, round(w, 0));
      return [copy, (x) => ({ ...drawn(mixPose(p0, p1, x), rest) })];
    };
    const pic = sheet.scrollTop < 1 ? to.querySelector<HTMLElement>("[data-pic]") : null;
    const runs = run([
      ...plates(a, b, r0),
      ...(mine ? [[ground, (x: number) => ({ opacity: part(x, 0, 0.9) })] as [HTMLElement, (x: number) => Keyframe]] : []),
      [to, (x) => ({ opacity: 1 - there(x) })],
      ...parts.flatMap((w): [HTMLElement, (x: number) => Keyframe][] => (pic && w.matches("[data-pic]") ? [flies(w, pic), [w, () => ({ opacity: 0 })]] : [[w, words(w)]])),
    ], s);
    if (opens && !from) onceDrawn(runs);
    let done = false, off = () => {};
    const start = rectOf(to);
    const t: Trip = { card: to, a, b, way: { spring: s, runs }, shift: [0, 0], end: () => {
      if (done) return;
      done = true;
      off();
      removeEventListener("click", press, true);
      backs.delete(t);
      if (trip === t) trip = undefined;
      if (opens) { for (const f of free) f(); veil = to.animate([{ opacity: 0 }, { opacity: 0 }], { duration: 0, fill: "both" }); }
      for (const a of runs) a.cancel();
      root.remove();
    } };
    /** A press on the plate on its way back is a press on its card: it turns round. */
    function press(e: MouseEvent) {
      const { at } = seen(t), over = (e.target as Element).closest?.("[aria-modal=true]");
      if (over && !layer.contains(over) && !over.contains(to!)) return; // a window that opened meanwhile, such as Cook, lies over the plate
      if (!e.detail || e.clientX < at.left || e.clientY < at.top || e.clientX > at.left + at.width || e.clientY > at.top + at.height) return;
      e.stopPropagation(); e.preventDefault();
      (to!.matches("button") ? to! : to!.querySelector<HTMLElement>("[data-opens]") ?? to!.querySelector<HTMLElement>("button"))?.click();
    }
    /** The page is his again: it can scroll, and the plate belongs to its card. One that is gone takes the plate along. */
    function follow() {
      if (done) return;
      if (!to!.isConnected) { runs[0].onfinish = null; root.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 120, fill: "both" }).onfinish = t.end; return; }
      const r = rectOf(to!);
      t.shift = [r.left - start.left, r.top - start.top];
      plate.style.translate = `${t.shift[0]}px ${t.shift[1]}px`;
      requestAnimationFrame(follow);
    }
    if (!opens) { backs.add(t); addEventListener("click", press, true); requestAnimationFrame(follow); }
    off = page?.leaves(t.end) ?? off;
    runs[0].onfinish = t.end;
    trip = t;
  }

  let stands = false, over = false; // the window goes to its own layer in the moment it is built, and has its place only then
  const comes = () => stands && go(true), leaves = () => go(false), all = [layer, sheet];
  for (const e of all) { e.addEventListener("introstart", comes); e.addEventListener("outrostart", leaves); }
  queueMicrotask(() => { stands = true; if (!over) go(true); });
  return {
    update(next: string | undefined) { if (next && next !== me) { me = next; if (open && !trip) { veil?.cancel(); veil = undefined; card = undefined; } } }, // empty: the page has let go of it, and it goes back to where it was
    destroy() {
      over = true;
      if (open) trip?.end(); // the page goes, and the window with it
      if (open || !trip) veil?.cancel();
    },
  };
}
