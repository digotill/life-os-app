// A picture opens out of its own tile and goes back into it, on the spring of unfold.ts. While it opens it is the real picture of the big
// view that moves, and all else in the view fades in behind and around it. On the way back the page has it all done already: what still
// flies is what is left of the view, no press lands on it but one on the picture itself, and that turns it round.
//   the view:             use:fly={{ key, tile, close }}, and `data-flies` on the picture in it (BigPic has it)
//   whoever closes it:    home(tile), before the view goes
//   all gone, this frame: clearFlights()
//   work that can wait:   await landed(el)
// With no tile on the screen the view fades, as a view does that has no picture.
import { onceDrawn } from "$lib/evenly";
import { endSwap } from "$lib/motion";
import { boxOf, spotOf, windowSize } from "$lib/shell/half-place";
import { here, type Kept } from "$lib/shell/keep.svelte";
import { drawn, fit, mixPose, now, part, run, speedOn, spring, type Pose, type Rect, type Way } from "./unfold";

type Tile = HTMLElement | null | undefined;
/** `key`: what is on show, a new one stands at once. `tile`: where it opens from. `close`: a press on the picture while it opens. */
export type Fly = { key: unknown; tile: () => Tile; close: () => void };
type Flight = { root: HTMLElement; pic: HTMLElement; tile?: HTMLElement; a: Pose; b: Pose; way: Way; /** how much all but the picture shows, at both ends */ dim: [number, number]; off: [number, number]; end: () => void; over: Promise<void> };
type Live = { node: HTMLElement; page?: Kept; flight?: Flight; stop: () => void };

const FADE = 150, OPEN = 0.0235, BACK = 0.027;
const SOON = 120; // ms: it answers the press at once, also while other work keeps the pictures from coming steadily
const GONE = 0.992; // so near to its tile the picture melts into it: what lies on the tile, such as its mark, comes softly
let live: Live | undefined; // the view that shows
const backs = new Set<Flight>(); // on their way into a tile

const mix = (a: number, b: number, x: number) => a + (b - a) * x;
const picOf = (root: Element) => root.querySelector<HTMLElement>("[data-flies]");
const over = (a: Rect, b: Rect): Rect => { const left = Math.max(a.left, b.left), top = Math.max(a.top, b.top); return { left, top, width: Math.min(a.left + a.width, b.left + b.width) - left, height: Math.min(a.top + a.height, b.top + b.height) - top }; };
/** A film, or the last picture of one: it stands in the middle of a box that may be wider. */
const isFilm = (pic: Element) => pic instanceof HTMLVideoElement || pic.hasAttribute("data-last");
/** The shape of the picture: a film stands in a box that may be wider. */
const shapeOf = (pic: HTMLElement, own: Rect, tile: Tile) => {
  if (!(pic instanceof HTMLVideoElement)) return own.width / own.height;
  const i = shownIn(tile);
  return pic.videoWidth / pic.videoHeight || (i && i.naturalWidth / i.naturalHeight) || 16 / 9;
};

/** The picture on a tile. A clip that is black shows the art of its game in its place, which is another picture. */
const shownIn = (tile: Tile) => tile?.querySelector<HTMLImageElement>(".th img, .pic img.in");
/** What the tile shows, drawn there and then: it stands under the picture of the view, which may still have to load it. */
function copyOf(img: HTMLImageElement) {
  const c = document.createElement("canvas"), z = Math.min(1, 640 / img.naturalWidth);
  c.width = Math.max(1, Math.round(img.naturalWidth * z)); c.height = Math.max(1, Math.round(img.naturalHeight * z));
  c.getContext("2d")!.drawImage(img, 0, 0, c.width, c.height);
  return c;
}
/** A film that goes home: its last picture goes in its place, drawn on a canvas. The film itself lies on a surface of its own, which the
    graphics chip must take apart before it can cut, round and fade it, and no step of the way shows until then. It lies unseen until all is gone. */
function lastOf(v: HTMLVideoElement): HTMLElement {
  if (v.readyState < 2 || !v.videoWidth || !v.offsetWidth) return v;
  const c = document.createElement("canvas"), z = Math.min(1, (v.offsetWidth * devicePixelRatio) / v.videoWidth, 1280 / v.videoWidth);
  c.width = Math.max(1, Math.round(v.videoWidth * z)); c.height = Math.max(1, Math.round(v.videoHeight * z));
  try { c.getContext("2d")!.drawImage(v, 0, 0, c.width, c.height); } catch { return v; }
  c.dataset.flies = c.dataset.last = "";
  c.style.cssText = "position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain";
  v.removeAttribute("data-flies");
  v.style.display = "none";
  v.after(c);
  return c;
}
/** Some of it is on the screen. */
export function onScreen(tile: Tile): tile is HTMLElement {
  if (!tile?.isConnected) return false;
  const at = boxOf(tile), pane = tile.closest("main"), win = windowSize();
  const seen = over(at, over(pane ? boxOf(pane) : at, { left: 0, top: 0, width: win.w, height: win.h }));
  return seen.width >= 2 && seen.height >= 2;
}
/** The picture as it lies on its tile. Nothing when that is not on the screen. */
function onTile(tile: Tile, shape: number): Pose | undefined {
  if (!onScreen(tile) || !(shape > 0)) return;
  const turn = +(tile.dataset.turn ?? 0); // a print that hangs a little askew: `data-turn` says by how many degrees
  const img = shownIn(tile), a = (turn * Math.PI) / 180, w = tile.offsetWidth, h = tile.offsetHeight, round = boxOf(tile);
  const z = w ? round.width / (w * Math.cos(a) + h * Math.sin(Math.abs(a))) : 1; // its scale: what the browser gives is the box around it
  const at = turn ? { left: round.left + (round.width - w * z) / 2, top: round.top + (round.height - h * z) / 2, width: w * z, height: h * z } : round;
  const box = fit(img ? boxOf(img) : at, shape, !img || getComputedStyle(img).objectFit !== "contain"), cut = over(box, at);
  return { box, cut, r: Math.max(0, (parseFloat(getComputedStyle(tile).borderTopLeftRadius) || 0) * z - Math.max(cut.left - at.left, cut.top - at.top)), turn };
}

const poseNow = ({ a, b, way, off }: Flight): Pose => {
  const p = mixPose(a, b, now(way).x), by = (r: Rect) => ({ ...r, left: r.left + off[0], top: r.top + off[1] });
  return { ...p, box: by(p.box), cut: by(p.cut) };
};
const dimAt = ([a, b]: [number, number], x: number) => mix(a, b, part(x, 0, 0.9));

/** The grounds behind the picture, such as the dark of the view: they fade for themselves, or they would take the picture along. An empty
    copy of each lies under it, and their own stay clear as long. */
function groundOf(root: HTMLElement, pic: HTMLElement) {
  const holds: Animation[] = [];
  let top: HTMLElement | undefined, at: HTMLElement | undefined;
  const chain: HTMLElement[] = [];
  for (let e = pic.parentElement; e; e = e.parentElement) { chain.unshift(e); if (e === root) break; }
  for (const e of chain) {
    const s = getComputedStyle(e);
    if (/^rgba\(0, 0, 0, 0\)$|^transparent$/.test(s.backgroundColor) && s.backgroundImage === "none" && s.boxShadow === "none") continue;
    const c = e.cloneNode(false) as HTMLElement;
    for (const n of ["id", "role", "aria-modal", "aria-label", "tabindex"]) c.removeAttribute(n);
    c.inert = true;
    if (e === root) Object.assign(c.style, { position: "absolute", inset: "0", opacity: "", transition: "none" });
    if (at) at.append(c); else top = c;
    at = c;
    holds.push(e.animate([{ backgroundColor: "transparent", backgroundImage: "none", boxShadow: "none", backdropFilter: "none", borderColor: "transparent" }], { duration: 0, fill: "both" }));
  }
  if (top) { top.style.zIndex = "-1"; root.prepend(top); }
  return { ground: top, holds };
}
/** All that lies in the view beside the picture. */
function beside(root: HTMLElement, pic: HTMLElement) {
  const all: HTMLElement[] = [];
  for (let e: HTMLElement = pic; e !== root; e = e.parentElement!) for (const c of e.parentElement!.children) if (c !== e && c instanceof HTMLElement) all.push(c);
  return all;
}

/** Sends the picture on its way from `at` to `to`. `home`: that is its tile, else it is its place in the view. `pale`: how much of the
    picture itself showed, when a finger that pulled it down let the page shine through. */
function send(root: HTMLElement, pic: HTMLElement, tile: Tile, at: Pose, to: Pose, v: number, dim: [number, number], home: boolean, landed: () => void, pale = 1): Flight {
  const own = boxOf(pic), inner = isFilm(pic) ? fit(own, at.box.width / at.box.height) : own;
  const s = spring(0, v, 1, home ? BACK : OPEN), { ground, holds } = groundOf(root, pic);
  const parts: Parameters<typeof run>[0] = [[pic, (x) => ({ ...drawn(mixPose(at, to, x), own, inner), opacity: home ? mix(pale, 1, part(x, 0, 0.3)) * (1 - part(x, GONE, 0.998)) : 1 })]];
  for (const e of beside(root, pic)) { const most = e === ground ? 1 : +getComputedStyle(e).opacity; parts.push([e, (x) => ({ opacity: most * dimAt(dim, x) })]); }
  holds.push(pic.animate([{ borderRadius: "0px" }], { duration: 0, fill: "both" })); // the clip rounds it: that one keeps its size
  // The place it came from stands empty, and it is there again in the moment the picture reaches it. Not lifted by the mouse meanwhile. A film
  // needs a moment until it shows something, so its tile stays that long.
  const box = tile?.closest<HTMLElement>(".jw") ?? tile;
  if (box) holds.push(...(home ? run([[box, (x) => ({ opacity: x < GONE ? 0 : 1, transform: "none" })]], s) : [box.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 1, delay: pic instanceof HTMLVideoElement ? 34 : 0, fill: "forwards" })]));
  const way: Way = { spring: s, runs: run(parts, s) };
  let done = false, tell = () => {};
  const f: Flight = { over: new Promise<void>((r) => (tell = r)), root, pic, tile: tile ?? undefined, a: at, b: to, way, dim, off: [0, 0], end: () => {
    if (done) return;
    done = true;
    for (const a of [...way.runs, ...holds]) a.cancel();
    ground?.remove();
    landed();
    tell();
  } };
  way.runs[0].onfinish = f.end;
  return f;
}
const rest = (pic: HTMLElement, own: Rect, shape: number): Pose => { const box = isFilm(pic) ? fit(own, shape) : own; return { box, cut: box, r: parseFloat(getComputedStyle(pic).borderTopLeftRadius) || 0, turn: 0 }; };

/** The view opens: its picture comes out of the tile. */
export function fly(node: HTMLElement, o: Fly) {
  const me: Live = { node, page: here(), stop };
  live = me;
  let box: Rect, win = windowSize();
  /** From where it is to its place in the view. */
  function go(at: Pose, dim: number, was?: Flight, tile?: Tile) {
    const pic = picOf(node)!, v = was ? now(was.way).v : 0;
    was?.end(); // measured while nothing draws it elsewhere
    const own = (box = boxOf(pic)), to = rest(pic, own, at.box.width / at.box.height);
    me.flight = send(node, pic, tile, at, to, was ? speedOn(was.a.box, was.b.box, v, at.box, to.box) : 0, [dim, 1], false, () => (me.flight = undefined));
  }
  function open() {
    endSwap(); // the page he pressed it on may still slide in: it stands now, and the photo lies over all of the window
    node.dataset.enters = "";
    node.animate([{ transform: "none" }, { transform: "none" }], 400); // it brings its own entrance: ui/glides.ts leaves alone what has one
    const pic = picOf(node), tile = o.tile(), own = pic && boxOf(pic);
    // It was still on its way back into that tile: it goes on from there, with its speed.
    const was = [...backs].find((b) => b.tile === tile), at = own?.width ? (was ? poseNow(was) : onTile(tile, shapeOf(pic!, own, tile))) : undefined;
    if (!at) { node.animate([{ opacity: 0 }, { opacity: 1 }], FADE); return; }
    const small = shownIn(tile);
    if (pic instanceof HTMLVideoElement) { if (small && !pic.poster) pic.poster = small.src; }
    else if (small?.complete && small.naturalWidth) pic!.prepend(copyOf(small));
    go(at, was ? dimAt(was.dim, now(was.way).x) : 0, was, tile);
    if (!was) onceDrawn(me.flight!.way.runs, SOON);
  }
  // Its size can still change: a small picture whose size was not known yet, or a film. It goes on from where it is to the new place.
  const sizes = new ResizeObserver(() => {
    const pic = picOf(node), w = windowSize(), old = box, f = me.flight;
    if (!pic?.offsetWidth || (Math.abs(old.width - pic.offsetWidth) < 1 && Math.abs(old.height - pic.offsetHeight) < 1)) return;
    if (w.w !== win.w || w.h !== win.h) { win = w; f?.end(); box = boxOf(pic); return; }
    go(f ? poseNow(f) : rest(pic, old, old.width / old.height), f ? dimAt(f.dim, now(f.way).x) : 1, f, f?.tile);
  });
  function watch() {
    sizes.disconnect();
    const pic = picOf(node);
    if (!pic) return;
    if (!me.flight) box = boxOf(pic);
    sizes.observe(pic);
  }
  // While it opens a press on the picture sends it back, also one that is let go once it stands. Buttons do what they always do.
  let aimed = false;
  const down = () => { aimed = !!me.flight; };
  const press = (e: MouseEvent) => {
    const was = aimed;
    aimed = false;
    if (!(me.flight || was) || (e.target as Element).closest("button, input, a, .cap, header")) return;
    e.stopPropagation(); e.preventDefault();
    o.close();
  };
  node.addEventListener("pointerdown", down, true);
  node.addEventListener("click", press, true);
  function stop() { sizes.disconnect(); node.removeEventListener("pointerdown", down, true); node.removeEventListener("click", press, true); me.flight?.end(); if (live === me) live = undefined; }
  open();
  watch();
  return {
    update(next: Fly) {
      const other = next.key !== o.key;
      o = next;
      if (other) { me.flight?.end(); queueMicrotask(() => { if (live === me) { me.flight?.end(); watch(); } }); }
    },
    destroy: stop,
  };
}

/** While the picture in `el` is on its way to its place in the view: ends when it is there. Undefined when it stands. What costs time waits for it (BigPic). */
export function landed(el: Node): Promise<void> | undefined { const f = live?.node.contains(el) && live.flight; return f ? f.over.then(() => landed(el)) : undefined; }

/** The mouse lies still over a wall while a picture goes home, this one or one in the other half: no tile answers it (`data-calm`) until it moves or the picture is there. */
function calm() {
  const walls = document.querySelectorAll<HTMLElement>(".jg");
  for (const w of walls) w.dataset.calm = "";
  const end = () => { for (const w of walls) delete w.dataset.calm; removeEventListener("pointermove", moved, true); };
  const moved = (e: PointerEvent) => { if (e.movementX || e.movementY) end(); }; // a page that changes under a still mouse says it moved too
  addEventListener("pointermove", moved, true);
  return end;
}

/** The view closes, and its picture goes into `tile`: call it before the view goes. What is left of the view lies over the page until then.
    A press on the picture on its way is a press on its tile: it opens once more. */
export function home(tile: Tile) {
  const l = live;
  if (!l?.node.isConnected) return;
  const { node, flight: was } = l, dimmed = node.style.opacity === "" ? 1 : +node.style.opacity;
  let pic = picOf(node);
  const own = pic && boxOf(pic), shape = pic && own?.width ? (was ? was.b.box.width / was.b.box.height : shapeOf(pic, own, tile)) : 0, to = onTile(tile, shape);
  const at = !pic || !own ? undefined : was ? poseNow(was) : rest(pic, own, shape), dim = was ? dimAt(was.dim, now(was.way).x) : dimmed;
  const v = was && at && to ? speedOn(was.a.box, was.b.box, now(was.way).v, at.box, to.box) : 0;
  l.stop();
  if (at && to && pic instanceof HTMLVideoElement) { pic.pause(); pic = lastOf(pic); }

  const root = node.cloneNode(false) as HTMLElement;
  for (const n of ["id", "role", "aria-modal", "aria-label", "tabindex"]) root.removeAttribute(n);
  root.inert = true;
  root.dataset.gone = "";
  root.style.pointerEvents = "none";
  document.body.append(root);
  for (const c of [...node.childNodes]) if ("moveBefore" in root && c.isConnected) (root as unknown as { moveBefore(e: Node, at: null): void }).moveBefore(c, null); else root.append(c);
  for (const f of root.querySelectorAll("video")) f.pause();

  let follow = () => {}, off = () => {}, press = (_: PointerEvent) => {};
  const wake = calm();
  const over = () => { root.remove(); wake(); off(); removeEventListener("scroll", follow, true); removeEventListener("pointerdown", press, true); };
  if (!at || !to || !pic) { // no way back: it fades where it stands
    const a = root.animate([{ opacity: dim }, { opacity: 0 }], { duration: FADE, fill: "both" });
    a.onfinish = over;
    off = l.page?.leaves(over) ?? off;
    return;
  }
  // A finger pulled it down: it starts from where it was let go, so what the finger did to it is taken off.
  root.style.opacity = "";
  const pulled = pic.closest<HTMLElement>("[data-swipe]");
  if (pulled) { pulled.style.transition = "none"; pulled.style.transform = ""; }
  const box = tile!.closest<HTMLElement>(".jw") ?? tile!;
  const f = send(root, pic, tile, at, to, v, [dim, 0], true, () => {
    backs.delete(f);
    over();
    if (box.isConnected && box.matches(":hover")) box.animate([{ transform: "none" }, {}], { duration: 120, easing: "ease-out" }); // the mouse lies on it: it lifts now
  }, dimmed);
  const start = boxOf(tile!);
  follow = () => { // the page scrolls on below it: it belongs to its tile
    if (!tile!.isConnected) return;
    const b = boxOf(tile!);
    f.off = [b.left - start.left, b.top - start.top];
    pic.style.translate = `${f.off[0]}px ${f.off[1]}px`;
  };
  press = (e) => {
    const { cut } = poseNow(f), { x, y } = spotOf(e);
    if (e.button || x < cut.left || y < cut.top || x > cut.left + cut.width || y > cut.top + cut.height) return;
    // It counts where the finger came down: by the time it is let go the picture has moved on, or lies in its tile.
    const go = (c: MouseEvent) => { c.stopPropagation(); c.preventDefault(); tile!.click(); }, forget = () => setTimeout(() => removeEventListener("click", go, true));
    addEventListener("click", go, { capture: true, once: true });
    for (const end of ["pointerup", "pointercancel"]) addEventListener(end, forget, { capture: true, once: true });
  };
  backs.add(f);
  addEventListener("scroll", follow, true);
  addEventListener("pointerdown", press, true);
  off = l.page?.leaves(f.end) ?? off;
}

/** Nothing flies any more, in this very moment. */
export function clearFlights() {
  live?.flight?.end();
  for (const f of [...backs]) f.end();
  for (const e of document.querySelectorAll("body > [data-gone]")) e.remove();
}
