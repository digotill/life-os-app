// Makes the small previews of clips in the webview, one at a time and only while the window is idle. Those of screenshots are made by Rust,
// several at a time (`makeShots`); a phone, and a screenshot in the middle of clips, goes the old way.
// A clip is its first video frame that is not black, from 1 s on, without the black bars inside the video; a screenshot is a
// downscaled copy. The JPEG is saved by Rust under the local state folder.
import { invoke } from "@tauri-apps/api/core";
import { previewsRest, url, type Clip } from "./library";
import { calm } from "./calm";
import { makePreviews } from "./previews";
import { onPhone } from "$lib/phone";
import { nextLook, looks, moments, lit, glow, unbar, maybeBars, fill, DARK, BLACK, type Box } from "./clips-logic";

const WIDTH = 640;
const FRAME = 960; // a frame is read this wide: with a third of it cut off, 640 are left
const BARS = 480; // and this wide the black bars in it are looked for
const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

/** Waits for one event of a video, or fails with it. */
const once = (v: HTMLVideoElement, name: string, go: () => void) => new Promise<void>((ok, bad) => { v.addEventListener(name, () => ok(), { once: true }); v.addEventListener("error", () => bad("video"), { once: true }); go(); });

// The black rule reads every picture at this size: 2,304 pixels, about 0.1 ms.
const LOOK = [64, 36] as const;
let small: OffscreenCanvasRenderingContext2D | undefined;
function litOf(bmp: ImageBitmap) {
  small ??= new OffscreenCanvas(...LOOK).getContext("2d", { willReadFrequently: true })!;
  small.drawImage(bmp, 0, 0, ...LOOK);
  return lit(small.getImageData(0, 0, ...LOOK).data);
}
// The bars need every line of it: 130,000 pixels, 1 to 5 ms.
let big: OffscreenCanvasRenderingContext2D | undefined;
function glowOf(bmp: ImageBitmap, was?: Uint8Array) {
  big ??= new OffscreenCanvas(1, 1).getContext("2d", { willReadFrequently: true })!;
  const w = barsWide(bmp.width), h = Math.round((bmp.height * w) / bmp.width);
  big.canvas.width = w; big.canvas.height = h;
  big.drawImage(bmp, 0, 0, w, h);
  return glow(big.getImageData(0, 0, w, h).data, was);
}
const barsWide = (width: number) => Math.min(BARS, width);
/** The part of the frame inside its bars. Where the frame is wider than what was looked at, a line more goes: it may be half bar. */
function inside(light: Uint8Array, { width, height }: ImageBitmap): Box | undefined {
  const b = unbar(light, barsWide(width)), k = width / barsWide(width);
  if (!b || k === 1) return b;
  const cut = (at: number, long: number, all: number) => { const from = Math.ceil((at + 0.5) * k); return at ? [from, Math.floor((at + long - 0.5) * k) - from] : [0, all]; };
  const [x, w] = cut(b.x, b.w, width), [y, h] = cut(b.y, b.h, height);
  return { x, y, w, h };
}

/** The first frame that is not almost all black, or the best of the ones looked at, and the part of it inside the black bars.
    Undefined: black at every moment. Null: black as far as it got. Past the time limit the best so far counts; a video that
    gives no frame at all fails. */
async function frame(src: string): Promise<{ bmp: ImageBitmap; box?: Box } | undefined | null> {
  const v = document.createElement("video");
  v.muted = true; v.preload = "metadata"; v.crossOrigin = "anonymous";
  let best: ImageBitmap | undefined, most = -1, late = false, whole = false, stop: ReturnType<typeof setTimeout> | undefined;
  let light: Uint8Array | undefined, same = 0; // what `same` moments have in common: a bar is black in all of them, a dark scene is not
  const limit = new Promise<never>((_, bad) => (stop = setTimeout(() => { late = true; bad("timeout"); }, 10_000)));
  const look = async () => {
    await once(v, "loadedmetadata", () => (v.src = src));
    for (const at = moments(v.duration); at.length && same < 3; ) {
      const found = most >= DARK; // the picture is there, and its dark sides are compared with the far end of the clip
      await once(v, "seeked", () => (v.currentTime = found ? at.pop()! : at.shift()!));
      // the decode and the scaling run off the main thread
      const bmp = await createImageBitmap(v, { resizeWidth: Math.min(FRAME, v.videoWidth), resizeQuality: "medium" });
      const share = late ? -1 : litOf(bmp);
      if (share >= DARK) { light = glowOf(bmp, light); same++; }
      if (share > most && !found) { best?.close(); best = bmp; most = share; } else bmp.close();
      if (late || (light && !maybeBars(light, barsWide(best!.width)))) return;
    }
    whole = true;
  };
  try { await Promise.race([look(), limit]); } catch (e) { if (most < 0) throw e; } finally { clearTimeout(stop); v.removeAttribute("src"); v.load(); }
  if (most >= BLACK) return { bmp: best!, box: same > 1 ? inside(light!, best!) : undefined };
  best?.close();
  return whole ? undefined : null;
}

const read = async (path: string, resizeWidth?: number) => createImageBitmap(await (await fetch(url(path))).blob(), resizeWidth ? { resizeWidth, resizeQuality: "medium" } : {});

/** The preview, undefined when there is nothing to see in it, or null when that is not sure. */
async function jpeg(path: string, video: boolean): Promise<Blob | undefined | null> {
  const got = video ? await frame(url(path)) : { bmp: await read(path, WIDTH), box: undefined };
  if (!got) return got;
  const { bmp, box } = got, { width, height } = bmp;
  if (!video && litOf(bmp) < BLACK) { bmp.close(); return undefined; }
  // The shape stays the one of the video, so no tile moves when its picture is made again.
  const b = fill(box ?? { x: 0, y: 0, w: width, h: height }, width, height), w = Math.min(WIDTH, Math.round(b.w));
  const cv = new OffscreenCanvas(w, Math.round((w * height) / width)), g = cv.getContext("2d")!;
  g.imageSmoothingQuality = "medium";
  g.drawImage(bmp, b.x, b.y, b.w, b.h, 0, 0, cv.width, cv.height);
  bmp.close();
  return cv.convertToBlob({ type: "image/jpeg", quality: 0.72 });
}

const sharp = new Set<string>(); // keys whose old small picture was made again, or could not be

/** Fills `thumb` on every clip that has none, and looks once at each picture made before the rules for black: a black one, or
    one with two dark sides, is made again. The old pictures of 320 px get sharp last. `visible` holds the keys on screen, read each round. `looked` holds what went
    through the rules, `seen` adds to it: true for black at every moment, and `sure` false when there was only the old picture
    to go by. A phone cannot save one, so there it only looks, and only at what is on screen: each picture comes over the
    link. `skip` holds the keys that were tried: give the same one again and none is tried twice. Returns a stop function. */
export function makeThumbs(list: Clip[], video: boolean, visible: Pick<Set<string>, "has" | "keys">, looked: Record<string, unknown>, done: (key: string, path: string) => void, seen: (key: string, black: boolean, sure?: boolean) => void, skip = new Set<string>()) {
  let live = true;
  let rest = 0; // until then no old picture gets sharper: battery saver is on
  const make = async (c: Clip, better = false) => {
    sharp.add(c.key);
    const pic = await jpeg(c.path, video);
    if (!pic) return better ? undefined : seen(c.key, true, pic === undefined); // the old picture is good, so it stays
    const saved = await invoke<string>("thumb_save", new Uint8Array(await pic.arrayBuffer()), { headers: { key: c.key } });
    if (saved) { seen(c.key, false); done(c.key, c.thumb ? `${saved}?${Date.now()}` : saved); } // made again under the same name: the old one is not to be shown
  };
  const check = async (c: Clip) => {
    const bmp = await read(c.thumb), share = litOf(bmp), bars = video && maybeBars(glowOf(bmp), barsWide(bmp.width));
    bmp.close();
    if (share >= DARK && !bars) return seen(c.key, false);
    if (c.cloud || onPhone()) return seen(c.key, share < BLACK, false); // no other moment to look at from here
    if (!video) return seen(c.key, share < BLACK);
    await calm();
    if (live) await make(c); else skip.delete(c.key);
  };
  const after = looks(list, skip, visible, looked);
  (async () => {
    for (;;) {
      await calm();
      if (!live) return;
      const next = onPhone() ? nextLook(list.filter((c) => c.thumb && visible.has(c.key)), skip, visible, looked) : after(performance.now() < rest ? undefined : sharp);
      if (next.sharper) {
        if (await previewsRest()) { rest = performance.now() + 60_000; continue; }
        try { await make(next.sharper, true); } catch { /* the old picture stays */ }
        await sleep(400);
        continue;
      }
      if (!next.make && !next.check.length) {
        if (rest) { rest = 0; await sleep(60_000); continue; }
        if (!onPhone() || !nextLook(list.filter((c) => c.thumb), skip, visible, looked, 1).check.length) return;
        await sleep(1000); // he may scroll to more
        continue;
      }
      for (const c of next.make ? [next.make] : next.check) {
        if (!live) return;
        skip.add(c.key);
        try { await (next.make ? make : check)(c); } catch { /* an unreadable file keeps what it has */ }
      }
      await sleep(150); // slower is fine, a steady frame rate is not negotiable
    }
  })();
  return () => (live = false);
}

/** The small pictures of screenshots, the ones on screen first. Each new one is looked at before it shows: a black one is only noted, and the
    game's picture stands there. Those of before the rules for black are looked at while the page is still. Returns a stop function. */
export function makeShots(list: Clip[], visible: Map<string, HTMLElement>, looked: Record<string, unknown>, done: (key: string, path: string, w: number, h: number) => void, seen: (key: string, black: boolean, sure?: boolean) => void) {
  const had = list.filter((c) => c.thumb).map((c) => ({ ...c, small: false })); // what is there and small gets sharp below
  const look = makeThumbs(onPhone() ? list : had, false, visible, looked, (key, path) => done(key, path, 0, 0), seen);
  if (onPhone()) return look;
  let live = true;
  const make = makePreviews(list.filter((c) => looked[c.key] !== 1), visible, async (key, path, w, h) => {
    const bmp = await read(path).catch(() => undefined), black = !!bmp && litOf(bmp) < BLACK;
    bmp?.close();
    if (!live) return;
    if (bmp) seen(key, black);
    if (!black) done(key, path, w, h);
  });
  return () => { live = false; look(); make(); };
}

/** Pictures of hidden videos, one at a time and only for the tiles on screen. They are in the memory of this window and never saved;
    the function that it returns takes them away. */
export function peeks(list: Clip[], visible: Pick<Set<string>, "has" | "keys">, done: (key: string, src: string) => void) {
  let live = true;
  const urls: string[] = [], tried = new Set<string>();
  (async () => {
    while (live) {
      const c = list.find((c) => !c.cloud && visible.has(c.key) && !tried.has(c.key));
      if (!c) { await sleep(300); continue; } // he may scroll to more
      tried.add(c.key);
      const pic = await jpeg(c.path, true).catch(() => null);
      if (pic && live) { urls.push(URL.createObjectURL(pic)); done(c.key, urls.at(-1)!); }
    }
  })();
  return () => { live = false; urls.forEach((u) => URL.revokeObjectURL(u)); };
}

export function duration(src: string) {
  return new Promise<number>((ok, bad) => {
    const v = document.createElement("video");
    v.muted = true; v.preload = "metadata";
    const end = () => { clearTimeout(stop); v.removeAttribute("src"); v.load(); };
    const stop = setTimeout(() => { end(); bad("timeout"); }, 8000);
    v.onerror = () => { end(); bad("video"); };
    v.onloadedmetadata = () => { const d = v.duration; end(); Number.isFinite(d) ? ok(d) : bad("length"); };
    v.src = src;
  });
}

/** Reads the length of every clip not in `known`, one at a time while the window is idle; the key stays the same until the file changes. Returns a stop function. */
export function probeLengths(list: Clip[], known: Record<string, number>, done: (key: string, sec: number) => void) {
  let live = true;
  (async () => {
    for (const c of list) {
      if (c.cloud || c.key in known) continue;
      await calm();
      if (!live) return;
      try { const d = await duration(url(c.path)); if (live) done(c.key, d); } catch { /* an unreadable file has no length */ }
      await sleep(100);
    }
  })();
  return () => (live = false);
}
