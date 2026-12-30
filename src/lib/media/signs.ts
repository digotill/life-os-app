// A deleted picture breaks into small signs in its own colours, and they drift down. Undo and "Put back" play it the other way round.
// One small canvas lies over each picture, only while it runs. The signs are made once, from a few letters filled with the picture, so
// a frame only moves them.
//   breakUp([{ key, el }])   the pictures go, `key` is what brings each one back (its path)
//   buildUp([{ key, el }])   and come again
//   fadeOut([{ key, el }])   they only fade; kept ones rise too. riseOut(el): the same for a large picture
//   loosen([{ key, el }])    they come loose and lock together again, where they stand
//   redraws(wall, list, …)   in `$effect.pre`: the list of a wall changes. What stays glides over, what comes back builds itself
//   comes(path)              was put back elsewhere: it builds itself where it is seen next
//   clearSigns()             all gone, in this very moment
import { tick } from "svelte";
import { prefs } from "$lib/prefs.svelte";
import { rateOf } from "$lib/prefs-logic";
import { tinyOf } from "./ahead";
import { onScreen } from "./fly";
import { CLOSE, FALL, FEW, GAP, RISE, SIGNS, fallen, own, samePlace, shift, shows, signOf, starts } from "./signs-logic";
import { fit, type Rect } from "./unfold";

type One = { key: string; el: HTMLElement | null | undefined };
type Play = {
  key: string; el: HTMLElement; canvas: HTMLCanvasElement; to: CanvasRenderingContext2D;
  whole: HTMLCanvasElement; /** the picture with the holes in it */ rest: CanvasRenderingContext2D; /** all signs in four rows of pictures, each one lighter */ signs: HTMLCanvasElement;
  cols: number; rows: number; w: number; h: number; start: Float32Array; order: Uint16Array; sway: Float32Array; drop: number; edge: number;
  /** 0 is the whole picture, 1 is all gone */ x: number; end: 0 | 1; /** when it was whole again */ stood?: number; holes: number; hides: Animation[]; done?: () => void;
};
const plays = new Map<string, Play>();
const kept = new Map<string, HTMLCanvasElement>(); // the pictures of the last delete, for Undo: the small copy of a file goes to the bin with it
let back: string[] = []; // put back on another page
const letters = new Map<string, HTMLCanvasElement>();
let frame = 0, last = 0;

const sheet = (w: number, h: number) => { const c = document.createElement("canvas"); c.width = Math.max(1, Math.round(w)); c.height = Math.max(1, Math.round(h)); return c; };
const pen = (c: HTMLCanvasElement) => c.getContext("2d")!;

/** Some of each kind of sign, white, to fill a picture with. */
function lettersOf(w: number, h: number) {
  const key = `${w}x${h}`, had = letters.get(key);
  if (had) return had;
  const N = 11, c = sheet(w * N, h * N * SIGNS.length), x = pen(c);
  x.fillStyle = "#fff"; x.textAlign = "center"; x.textBaseline = "middle"; x.font = `600 ${Math.round(h * 1.09)}px Consolas, monospace`;
  SIGNS.forEach((s, k) => { for (let i = 0; i < N * N; i++) x.fillText(s[(i * 7 + ((i / N) | 0) * 3) % s.length], ((i % N) + 0.5) * w, (k * N + ((i / N) | 0) + 0.54) * h); });
  if (letters.size > 3) letters.clear();
  letters.set(key, c);
  return c;
}

/** The picture in a tile or a big view: the last one that is there, as it lies over the ones before. */
function picIn(el: HTMLElement): HTMLImageElement | HTMLVideoElement | undefined {
  const all = [...(el.matches("img, video") ? [el] : []), ...el.querySelectorAll<HTMLElement>("img, video")] as (HTMLImageElement | HTMLVideoElement)[];
  const there = all.filter((e) => (e instanceof HTMLVideoElement ? e.videoWidth && e.readyState > 1 : e.complete && e.naturalWidth) && e.offsetWidth);
  return there.find((e) => e.matches(".in")) ?? there[0];
}

/** Draws the picture of `el` as it lies there, `r` points to a pixel of the page. */
function shot(el: HTMLElement, at: DOMRect, r: number, from?: HTMLCanvasElement) {
  const c = sheet(at.width * r, at.height * r), x = pen(c), pic = from ?? picIn(el);
  if (!pic) return;
  const tile = el.matches(".jw") ? (el.firstElementChild as HTMLElement) : el;
  x.beginPath(); x.roundRect(0, 0, c.width, c.height, Math.min((parseFloat(getComputedStyle(tile).borderTopLeftRadius) || 0) * r, c.width / 2)); x.clip();
  if (pic instanceof HTMLCanvasElement) { x.drawImage(pic, 0, 0, c.width, c.height); return c; }
  const box = pic.getBoundingClientRect(), shape = pic instanceof HTMLVideoElement ? pic.videoWidth / pic.videoHeight : pic.naturalWidth / pic.naturalHeight;
  const p: Rect = fit(box, shape, getComputedStyle(pic).objectFit === "cover");
  x.drawImage(tinyOf(pic) ?? pic, (p.left - at.left) * r, (p.top - at.top) * r, p.width * r, p.height * r);
  return c;
}

/** Lays a canvas over `el`, in the page it belongs to: it scrolls along. */
function make({ key, el }: { key: string; el: HTMLElement }, n: number, x: number, from?: HTMLCanvasElement): Play | undefined {
  const at = el.getBoundingClientRect(), page = el.closest<HTMLElement>("main .page") ?? document.body;
  if (at.width < 8 || at.height < 8) return;
  const r = Math.min(devicePixelRatio, Math.sqrt(1.6e6 / (at.width * at.height))), whole = shot(el, at, r, from);
  if (!whole) return;
  const size = signOf(at.width, at.height, n), k = size.k, cols = Math.max(1, Math.round(at.width / size.w / k)), rows = Math.max(1, Math.round(at.height / size.h / k));
  const sw = Math.max(2, Math.round((size.w * r))), sh = Math.max(2, Math.round(size.h * r)), w = sw * k, h = sh * k; // w, h: of one piece
  // Each sign has the one colour of the place it came from.
  const few = sheet(cols * k, rows * k), signs = sheet(cols * w, rows * h * SIGNS.length), s = pen(signs), all = lettersOf(sw, sh);
  pen(few).drawImage(whole, 0, 0, few.width, few.height);
  s.imageSmoothingEnabled = false;
  SIGNS.forEach((_, i) => {
    const part = all.height / SIGNS.length, top = i * rows * h;
    s.save(); s.beginPath(); s.rect(0, top, signs.width, rows * h); s.clip();
    for (let y = 0; y < rows * h; y += part) for (let q = 0; q < signs.width; q += all.width) s.drawImage(all, 0, i * part, all.width, part, q, top + y, all.width, part);
    s.restore();
  });
  s.globalCompositeOperation = "source-atop";
  SIGNS.forEach((_, i) => s.drawImage(few, 0, i * rows * h, signs.width, rows * h));

  const drop = Math.min(at.height * 0.55, 150), edge = 10, canvas = sheet((at.width + 2 * edge) * r, (at.height + drop + 8) * r), rest = pen(sheet(whole.width, whole.height));
  Object.assign(canvas.style, { position: "absolute", left: "0", top: "0", width: `${at.width + 2 * edge}px`, height: `${at.height + drop + 8}px`, pointerEvents: "none", zIndex: page === document.body ? "51" : "2" });
  canvas.dataset.gone = canvas.dataset.signs = ""; canvas.ariaHidden = "true";
  page.append(canvas);
  const start = starts(cols, rows);
  const p: Play = { key, el, canvas, to: pen(canvas), whole, rest, signs, cols, rows, w, h, start, order: new Uint16Array(start.length).map((_, i) => i).sort((a, b) => start[a] - start[b]), sway: new Float32Array(start.length).map(() => (Math.random() - 0.5) * 2 * edge * r), drop: drop * r, edge: edge * r, x, end: x ? 0 : 1, holes: 0, hides: [] };
  over(p, el);
  rest.drawImage(whole, 0, 0); // draw() makes the holes
  return p;
}
/** Puts the canvas where `el` is. */
function over(p: Play, el: HTMLElement) {
  p.el = el;
  const s = p.canvas.style, at = el.getBoundingClientRect();
  s.left = s.top = "0";
  const zero = p.canvas.getBoundingClientRect(), z = zero.width / p.canvas.offsetWidth || 1;
  s.left = `${(at.left - zero.left) / z - p.edge / (p.whole.width / at.width)}px`;
  s.top = `${(at.top - zero.top) / z}px`;
}

function draw(p: Play) {
  const { to, whole, rest, signs, cols, rows, w, h, start, order, sway, drop, edge, x } = p, cw = whole.width / cols, ch = whole.height / rows;
  // The holes: a sign that goes leaves one, one that is back fills it.
  let n = p.holes;
  while (n < order.length && own(x, start[order[n]]) > 0) { const i = order[n++]; hole(i, true); }
  while (n > 0 && own(x, start[order[n - 1]]) <= 0) { const i = order[--n]; hole(i, false); }
  p.holes = n;
  function hole(i: number, open: boolean) {
    const l = Math.floor((i % cols) * cw), t = Math.floor(((i / cols) | 0) * ch), a = Math.ceil(cw) + 1, b = Math.ceil(ch) + 1;
    if (open) rest.clearRect(l, t, a, b); else rest.drawImage(whole, l, t, a, b, l, t, a, b);
  }
  to.globalAlpha = 1;
  to.clearRect(0, 0, p.canvas.width, p.canvas.height);
  if (n < order.length) to.drawImage(rest.canvas, edge, 0);
  let pale = 1;
  for (let k = 0; k < n; k++) {
    const i = order[k], t = own(x, start[i]);
    if (t >= 1) continue;
    const c = i % cols, y = (i / cols) | 0, a = Math.ceil(shows(t) * 12) / 12;
    if (a !== pale) to.globalAlpha = pale = a;
    to.drawImage(signs, c * w, (y + Math.min(3, (t * 4) | 0) * rows) * h, w, h, Math.round(edge + c * cw + sway[i] * t), Math.round(y * ch + drop * fallen(t)), w, h);
  }
}

/** What it lies in still comes: a shelf that was empty and has one again. Its picture stands until that is there. */
function fades(el: HTMLElement) {
  for (let e = el.parentElement; e && e.localName !== "main"; e = e.parentElement) if (+getComputedStyle(e).opacity < 0.99) return true;
  return false;
}
function step(at: number) {
  frame = 0;
  const by = last ? Math.min(at - last, 50) * rateOf(prefs.speed) : 0;
  last = at;
  for (const p of [...plays.values()]) {
    p.x = p.end ? Math.min(1, p.x + by / FALL) : Math.max(0, p.x - by / RISE);
    if (p.canvas.isConnected && (p.x !== p.end || (!p.end && at - (p.stood ??= at) < 700 && fades(p.el)))) draw(p); else finish(p);
  }
  if (plays.size) frame = requestAnimationFrame(step); else last = 0;
}
const go = () => { if (!frame) { last = 0; frame = requestAnimationFrame(step); } };
function finish(p: Play) {
  if (plays.get(p.key) === p) plays.delete(p.key);
  p.canvas.remove();
  for (const a of p.hides) a.cancel();
  p.done?.();
}

type There = { key: string; el: HTMLElement };
const there = (o: One): o is There => onScreen(o.el);
const drawable = (o: There) => plays.has(o.key) || !!picIn(o.el);

/** They break and fall, the first six of those that are on the screen. The others only fade. Ends when the rest may close the gap. */
export function breakUp(all: One[]): Promise<void> {
  const here = all.filter(there), seen = here.filter(drawable).slice(0, FEW), rest = fadeOut(here.filter((o) => !seen.includes(o)));
  if (seen.length) kept.clear();
  for (const o of seen) {
    const was = plays.get(o.key), p = was ?? make(o, seen.length, 0);
    if (!p) continue;
    p.end = 1; p.done = undefined;
    for (const a of p.hides) a.cancel();
    p.hides = [];
    draw(p);
    plays.set(o.key, p); kept.set(o.key, p.whole);
    p.hides = [o.el.animate([{ opacity: 1 }, { opacity: 0 }], { duration: was ? 1 : 90, fill: "forwards" })]; // what lies on it goes softly. When it could not be deleted it shows again
  }
  if (plays.size) go();
  return rest;
}
/** They fade away, with no signs. `up`: they are kept, so they rise while a deleted one falls. Ends when the rest may close the gap. */
export function fadeOut(all: One[], up = false): Promise<void> {
  for (const o of all) o.el?.animate(up ? RISES : [{ opacity: 1 }, { opacity: 0 }], { duration: GAP, fill: "forwards" });
  return new Promise((r) => setTimeout(r, GAP / rateOf(prefs.speed)));
}

const RISES = [{ opacity: 1, transform: "none", easing: "ease-in" }, { opacity: 0, transform: "translateY(-44px)" }];
/** The large picture in `el` is kept: it rises and fades, over the next one that stands there already. */
export function riseOut(el: HTMLElement | null) {
  const at = el?.getBoundingClientRect(), c = at?.width ? shot(el!, at, Math.min(devicePixelRatio, Math.sqrt(1.6e6 / (at.width * at.height)))) : undefined;
  if (!at || !c) return;
  Object.assign(c.style, { position: "absolute", left: "0", top: "0", width: `${at.width}px`, height: `${at.height}px`, pointerEvents: "none", zIndex: "51" });
  c.dataset.gone = ""; c.ariaHidden = "true";
  document.body.append(c);
  const zero = c.getBoundingClientRect(), z = zero.width / c.offsetWidth || 1;
  Object.assign(c.style, { left: `${(at.left - zero.left) / z}px`, top: `${(at.top - zero.top) / z}px` });
  c.animate(RISES, { duration: 260, fill: "forwards" }).onfinish = () => c.remove();
}
/** They go up and away, whole: put back, to somewhere else. */
export function riseAway(all: One[]): Promise<void> {
  for (const o of all) o.el?.animate([{ opacity: 1, transform: "none" }, { opacity: 0, transform: "translateY(-14px)" }], { duration: 170, easing: "ease-in", fill: "forwards" });
  return new Promise((r) => setTimeout(r, 170 / rateOf(prefs.speed)));
}

/** They come together again, each where it stands now. One that still falls turns round. Ends when all of them are there. */
export async function buildUp(all: One[]): Promise<void> {
  const seen = all.filter(there).slice(0, FEW);
  await Promise.all(seen.map(async (o) => {
    const hide = () => o.el.animate([{ opacity: 0 }, { opacity: 0 }], { duration: 1, fill: "both" });
    let p = plays.get(o.key), hides = [hide()];
    if (!p) {
      const from = kept.get(o.key);
      for (let i = 0; !from && !picIn(o.el) && i < 25; i++) await new Promise((r) => setTimeout(r, 20)); // its picture is on the way
      if (o.el.isConnected) p = make(o, seen.length, 1, from);
    } else over(p, o.el);
    if (!p) { for (const a of hides) a.cancel(); o.el.animate([{ opacity: 0 }, { opacity: 1 }], 150); return; }
    p.end = 0; p.hides = hides;
    draw(p);
    plays.set(o.key, p);
    go();
    await new Promise<void>((r) => (p.done = r));
  }));
  for (const o of all) kept.delete(o.key);
}

/** Before it goes back to its folder: the signs come loose and lock together. Ends when they did. */
export async function loosen(all: One[]): Promise<void> {
  const seen = all.filter(there).filter(drawable).slice(0, FEW);
  await Promise.all(seen.map((o) => {
    const p = plays.get(o.key) ?? make(o, seen.length, 0.8);
    if (!p) return;
    p.end = 0; p.hides = [o.el.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 60, fill: "both" })];
    draw(p);
    p.canvas.animate([{ opacity: 0 }, { opacity: 1 }], 60);
    plays.set(o.key, p);
    go();
    return new Promise<void>((r) => (p.done = r));
  }));
}

/** It was put back on another page. */
export function comes(path: string) { back = [...back.slice(-49), path]; }

/** The list of a wall changes: call it in `$effect.pre`, so the old one still stands there. `box` finds the tile of a path, `glide`: something
    was deleted, so what stays closes the gap. Without a `wall` the page itself does that. */
export function redraws(wall: HTMLElement | null | undefined, list: readonly { path: string }[], box: (path: string) => HTMLElement | null | undefined, glide = false) {
  const due = kept.size || back.length ? [...new Set(list.map((c) => c.path))].filter((p) => kept.has(p) || back.some((b) => samePlace(p, b))) : [];
  if (!glide && !due.length) return;
  const closes = places(wall), away = due.some((p) => !kept.has(p));
  back = back.filter((b) => !due.some((p) => samePlace(p, b)));
  tick().then(async () => {
    closes();
    for (let i = 0; away && i < 40 && !due.some((p) => box(p)); i++) await new Promise(requestAnimationFrame); // the page is only being built
    if (due.length) buildUp(due.map((key) => ({ key, el: box(key) })));
  });
}

/** Where everything in the wall stands: its tiles (`.jw`, or `data-glides`) and headings. `closes()` when it has changed, and all that is still there glides over. */
function places(wall: HTMLElement | null | undefined) {
  const all = () => (wall?.isConnected ? [...wall.querySelectorAll<HTMLElement>(".jw, .lab, [data-glides]")] : []);
  const name = (e: HTMLElement) => e.dataset.key ?? e.querySelector<HTMLElement>("[data-key]")?.dataset.key ?? `lab ${e.textContent?.replace(/\d+\s*$/, "").trim()}`;
  const was = new Map(all().map((e) => [name(e), e.getBoundingClientRect()]));
  const near = (r: DOMRect) => r.bottom > -60 && r.top < innerHeight + 60;
  return () => {
    const now = all();
    for (const e of now) for (const a of e.getAnimations()) if (a.id === "gap") a.cancel();
    const moves = now.map((e) => [e, was.get(name(e)), e.getBoundingClientRect()] as const);
    for (const [e, old, at] of moves) {
      if (!near(at) && !(old && near(old))) continue;
      const from = old && shift(old, at), how = { duration: CLOSE, easing: "cubic-bezier(0.23, 1, 0.32, 1)", id: "gap" };
      if (from) e.animate([{ transform: from, transformOrigin: "0 0" }, { transform: "none", transformOrigin: "0 0" }], how);
      else if (!old) e.animate([{ opacity: 0 }, {}], how);
    }
  };
}

/** All gone, in this very moment. */
export function clearSigns() {
  for (const p of [...plays.values()]) finish(p);
  kept.clear(); back = [];
}
