// The wallpaper behind the pages: which picture, what lies over it, and the glass on it. The settings hold the choice, `trial` what a slider
// shows before it is let go. While one moves, the filters are live (Paint.svelte). Then all that belongs to the picture is baked into one
// still picture, so nothing is worked out again while a page scrolls over it.
import { invoke } from "@tauri-apps/api/core";
import { url } from "$lib/media/library";
import { prefs, setPref } from "$lib/prefs.svelte";
import { onLook, schemeIsDark, theme } from "$lib/theme.svelte";
import { FRESH, SMALL, clearAs, edgeOf, isFlat, isFresh, tone, toneCss, veil, wallOf, type Look, type Tune } from "./wall-logic";

type Trial = { id?: string; tune?: Tune; edges?: number; clear?: number; kind?: string };
/** `ticks`: something that was looked up has come, such as the brightness of a picture. `scene`: the slow scene that is tried behind the page.
    `back`: Overview was opened from the page Wallpapers to see it whole, and shows the way back. */
export const wall = $state({ trial: {} as Trial, ticks: 0, scene: "", back: false });

export const idNow = () => wall.trial.id ?? prefs.background;
export const kindNow = () => wall.trial.kind ?? prefs.glassKind;
export const clearNow = () => wall.trial.clear ?? prefs.glassClear;
export const edgesNow = () => wall.trial.edges ?? prefs.wallEdges;
export const tuneNow = (id = idNow()): Tune => (id === idNow() && wall.trial.tune) || prefs.wallTune[id] || FRESH;

/** The file of a wallpaper in one look. Your own picture is the same in both. "" when there is none. */
export const fileOf = (id: string, dark: boolean) => (isFlat(id) ? "" : id === "own" ? (prefs.wallOwn ? url(prefs.wallOwn) : "") : `/wall/${id}-${dark ? "d" : "l"}.webp`);

// ---- How bright a picture is, for the veil

const W = 96, H = 60;
const looks = new Map<string, Look | Promise<Look | undefined>>(), sheets = new Map<string, Promise<HTMLImageElement>>();
const load = async (src: string) => { const i = new Image(); i.crossOrigin = "anonymous"; i.src = src; await i.decode(); return i; };
function pixels(img: CanvasImageSource, y?: number): Look {
  const g = new OffscreenCanvas(W, H).getContext("2d", { willReadFrequently: true })!;
  g.imageSmoothingQuality = "medium";
  if (y === undefined) g.drawImage(img, 0, 0, W, H); else g.drawImage(img, 0, y, 320, 200, 0, 0, W, H);
  const d = g.getImageData(0, 0, W, H).data, px = new Uint8ClampedArray(W * H * 3);
  let sum = 0;
  for (let i = 0; i < W * H; i++) for (let c = 0; c < 3; c++) sum += px[i * 3 + c] = d[i * 4 + c];
  return { px, mid: sum / (px.length * 255) };
}
const lookKey = (id: string, dark: boolean) => (id === "own" ? fileOf(id, dark) : `${id}-${dark ? "d" : "l"}`);
async function lookUp(id: string, dark: boolean): Promise<Look | undefined> {
  const key = lookKey(id, dark), had = looks.get(key);
  if (had) return had;
  const asked = (async () => {
    if (id === "own") return pixels(await load(fileOf(id, dark)));
    const s = dark ? "d" : "l";
    if (!sheets.has(s)) sheets.set(s, load(`/wall/small-${s}.jpg`));
    return pixels(await sheets.get(s)!, 200 * SMALL.indexOf(id));
  })().then((l) => { looks.set(key, l); wall.ticks++; return l; }, () => { looks.delete(key); return undefined; });
  looks.set(key, asked);
  return asked;
}

// What was worked out the last time, so the first picture of the window has its veil at once.
const KEY = "wall.held";
let held: Record<string, [slope: number, up: number, veil: number]> = {};
try { held = JSON.parse(localStorage.getItem(KEY) ?? "{}") ?? {}; } catch {}
function sums(id: string, dark: boolean): [number, number, number] {
  const t = tuneNow(id), look = looks.get(lookKey(id, dark)), key = `${lookKey(id, dark)} ${t.bright} ${t.contrast}`;
  if (held[key]) return held[key];
  if (!look || look instanceof Promise) { void lookUp(id, dark); return Object.entries(held).find(([k]) => k.startsWith(lookKey(id, dark) + " "))?.[1] ?? [1, 0, 0.3]; }
  const { slope, up } = tone(t, look.mid), all: [number, number, number] = [slope, up, veil(look, dark, { slope, up })];
  if (!wall.trial.tune) { // a slider on its way asks for many that nobody needs again
    held[key] = all;
    held = Object.fromEntries(Object.entries(held).slice(-24));
    try { localStorage.setItem(KEY, JSON.stringify(held)); } catch {}
  }
  return all;
}

// ---- One still picture

/** By what is in it: the address of the baked picture. The last few stay, for light and dark and back. */
const baked = new Map<string, string>(), baking = new Set<string>();
export type Shown = { src: string; filter: string; glow: string; hot: boolean; shine: number; veil: number; edges: number };
const lightOf = (id: string, dark: boolean, shine: number) => (wallOf(id).lit && shine > 0 ? { glow: `/wall/${id}-m.webp`, hot: wallOf(id).lit === "hot" && dark, shine: Math.min(1, (0.8 * shine) / 100) } : { glow: "", hot: false, shine: 0 });

/** What Paint draws for the wallpaper in use in one look, undefined for a flat one. */
export function shown(dark = schemeIsDark()): Shown | undefined {
  wall.ticks;
  const id = idNow(), src = fileOf(id, dark);
  if (!src) return undefined;
  const [slope, up, v] = sums(id, dark), filter = toneCss({ slope, up }), light = lightOf(id, dark, tuneNow(id).shine), over = { veil: v, edges: edgeOf(edgesNow(), dark) };
  const done = baked.get(keyOf(src, filter, light));
  return done ? { src: done, filter: "", glow: "", hot: false, shine: 0, ...over } : { src, filter, ...light, ...over };
}
const keyOf = (src: string, filter: string, l: { glow: string; hot: boolean; shine: number }) => [src, filter, l.glow, l.glow && l.shine, l.glow && theme.palette].join("|");

/** The colour of the light in one look, also in the one that does not show (`.glow` in Paint.svelte is the same). */
function lightColour(s: Shown, dark: boolean) {
  const e = document.createElement("i");
  Object.assign(e.dataset, { palette: theme.palette, scheme: dark ? "dark" : "light", probe: "" });
  e.style.color = s.hot ? "oklch(from var(--accent) 0.72 calc(c * 1.5) h)" : "var(--accent)";
  document.body.append(e);
  const colour = getComputedStyle(e).color;
  e.remove();
  return colour;
}
/** Bakes what `s`, the wallpaper in one look, still works out live. */
export async function bake(s: Shown, dark: boolean) {
  const key = keyOf(s.src, s.filter, s);
  if ((!s.filter && !s.glow) || baked.has(key) || baking.has(key)) return;
  baking.add(key);
  try {
    const [img, light] = await Promise.all([load(s.src), s.glow ? load(s.glow) : undefined]), w = img.naturalWidth, h = img.naturalHeight;
    const make = () => { const g = new OffscreenCanvas(w, h).getContext("2d")!; return g; };
    const g = make();
    if (s.filter) g.filter = s.filter;
    g.drawImage(img, 0, 0);
    g.filter = "none";
    if (light) { const colour = lightColour(s, dark); // the light is white where it shines: that much of the picture goes, and that much of the colour comes
      const a = make();
      a.fillStyle = "#000"; a.fillRect(0, 0, w, h); a.globalAlpha = s.shine; a.drawImage(light, 0, 0, w, h); a.globalAlpha = 1;
      const b = make();
      b.drawImage(a.canvas, 0, 0); b.globalCompositeOperation = "difference"; b.fillStyle = "#fff"; b.fillRect(0, 0, w, h);
      a.globalCompositeOperation = "multiply"; a.fillStyle = colour; a.fillRect(0, 0, w, h);
      g.globalCompositeOperation = "multiply"; g.drawImage(b.canvas, 0, 0);
      g.globalCompositeOperation = "lighter"; g.drawImage(a.canvas, 0, 0);
    }
    const to = URL.createObjectURL(await g.canvas.convertToBlob({ type: "image/jpeg", quality: 0.95 }));
    await load(to); // decoded before it takes the place of the live one, or the wall blinks
    baked.set(key, to);
    for (const [k, u] of baked) { if (baked.size <= 4) break; baked.delete(k); setTimeout(() => URL.revokeObjectURL(u), 5000); }
    wall.ticks++;
  } catch { /* the live one stays: it looks the same */ } finally { baking.delete(key); }
}

// ---- Before a change of the look

const ready = new Map<string, Promise<unknown>>();
/** Loads and decodes the picture of a wallpaper in one look, and knows its veil. A change that starts before that blinks. */
export function prepare(dark: boolean, id = idNow()): Promise<unknown> {
  const src = fileOf(id, dark);
  if (!src) return Promise.resolve();
  const all = [id === idNow() ? (shown(dark)?.src ?? src) : src, ...(wallOf(id).lit ? [`/wall/${id}-m.webp`] : [])];
  // The images are held for a while: a decoded picture that nobody holds is thrown away.
  const p = Promise.all([lookUp(id, dark), ...all.map((s) => load(s).catch(() => undefined))]);
  ready.set(src, p); setTimeout(() => ready.get(src) === p && ready.delete(src), 5000);
  return Promise.race([p, new Promise((r) => setTimeout(r, 900))]); // a press never waits longer than this
}
onLook((dark) => prepare(dark));

/** Writes the look of the glass and the kind of ground on <html>. In an effect of the layout. */
export function dress() {
  const el = document.documentElement, id = idNow(), pic = !!fileOf(id, true);
  el.dataset.bg = pic ? "pic" : isFlat(id) ? id : "plain";
  el.dataset.look = kindNow();
  el.dataset.font = prefs.font;
  el.toggleAttribute("data-bare-words", !prefs.wordGlow);
  el.toggleAttribute("data-film", !!wall.scene);
  el.style.setProperty("--clear", clearAs(clearNow()));
}

// ---- The choices

/** One wallpaper keeps its own values. Fresh ones leave no line in the file. */
export function keepTune(id: string, t: Tune) {
  const all = { ...prefs.wallTune };
  if (isFresh(t)) delete all[id]; else all[id] = t;
  return setPref("wallTune", all);
}

const LONG = 2880, HIGH = 1800;
/** Makes the picture in use from any picture or film: as large as the screen, its middle, as a JPEG on this PC. A film gives one still frame:
    a film that runs behind all the glass would draw the whole window anew for each of its pictures. Gives how wide it is. */
export async function takeOwn(src: string, film: boolean): Promise<number> {
  let img: CanvasImageSource, w: number, h: number, end = () => {};
  if (film) {
    const v = document.createElement("video");
    v.muted = true; v.preload = "auto"; v.crossOrigin = "anonymous";
    const at = (name: string) => new Promise<void>((ok, bad) => { v.addEventListener(name, () => ok(), { once: true }); v.addEventListener("error", () => bad("This film cannot be opened."), { once: true }); setTimeout(() => bad("This film takes too long to open."), 60_000); });
    const known = at("loadeddata"); v.src = src; await known;
    const there = at("seeked"); v.currentTime = Math.min(2, v.duration / 2 || 0); await there;
    [img, w, h] = [v, v.videoWidth, v.videoHeight]; end = () => { v.removeAttribute("src"); v.load(); };
  } else {
    const i = await load(src).catch(() => { throw "This file is not a picture Life OS can open. Try a JPG or a PNG."; });
    [img, w, h] = [i, i.naturalWidth, i.naturalHeight];
  }
  const k = Math.min(1, Math.max(LONG / w, HIGH / h)), W2 = Math.min(LONG, Math.round(w * k)), H2 = Math.min(HIGH, Math.round(h * k));
  const g = new OffscreenCanvas(W2, H2).getContext("2d")!;
  g.imageSmoothingQuality = "high";
  g.drawImage(img, (W2 - w * k) / 2, (H2 - h * k) / 2, w * k, h * k);
  end();
  const pic = await g.canvas.convertToBlob({ type: "image/jpeg", quality: 0.94 });
  await setPref("wallOwn", await invoke<string>("wall_save", new Uint8Array(await pic.arrayBuffer())));
  return w;
}
