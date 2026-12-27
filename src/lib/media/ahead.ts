// Large pictures, read before they are shown: the one that opens and the ones beside it. Reading one takes a tenth of a second and more, so
// it is never left to the frame that draws it. One longer than the screen is made smaller beside the page (smaller.worker.ts); the file
// itself comes only for zoom (BigPic). Only those asked for last are kept.
const LONG = 2880; // px, the longer side

/** A picture that can stand in the page at once, with the size of its file. */
export type Full = { el: HTMLImageElement; w: number; h: number; /** it is a smaller one than the file */ less: boolean };
type Held = { full?: Full; /** of the file, once its first bytes are here */ wide: number; coming: Promise<Full | undefined>; stop: AbortController };
const held = new Map<string, Held>();

/** The held pictures that go, and the new ones to load, when `want` is wanted. Those of `shown` stay as well, unless nothing is wanted at all. */
export const change = (have: Iterable<string>, want: string[], shown: Pick<Set<string>, "has"> = new Set()) => {
  const has = new Set(have), w = new Set(want.filter(Boolean));
  return { drop: [...has].filter((u) => !w.has(u) && !(w.size && shown.has(u))), load: [...w].filter((u) => !has.has(u)) };
};
/** How a picture of this size is kept: no longer than the screen. Undefined when it is not longer. */
export const shorter = (w: number, h: number) => (Math.max(w, h) <= LONG ? undefined : w >= h ? { resizeWidth: LONG } : { resizeHeight: LONG });

let helper: Worker | undefined, wishes = 0;
type Less = { out?: Blob; tiny?: ImageBitmap };
const answers = new Map<number, (a: Less) => void>();
const tinies = new WeakMap<Element, ImageBitmap>();
/** Half a large picture, ready to be drawn at once: to draw the picture itself would read it once more, in that very frame (signs.ts). */
export const tinyOf = (el: Element) => tinies.get(el);
/** A smaller copy of a picture. Empty: it cannot be made. */
function smaller(blob: Blob, how: object) {
  helper ??= Object.assign(new Worker(new URL("./smaller.worker.ts", import.meta.url), { type: "module" }), {
    onmessage: ({ data }: MessageEvent) => { answers.get(data.id)?.(data); answers.delete(data.id); },
    onerror: () => { for (const f of answers.values()) f({}); answers.clear(); },
  });
  const id = ++wishes;
  return new Promise<Less>((r) => { answers.set(id, r); helper!.postMessage({ id, blob, how }); });
}

async function read(u: string, stop: AbortSignal, sized: (w: number) => void): Promise<Full> {
  const i = new Image();
  i.decoding = "async"; i.draggable = false;
  i.src = u;
  stop.addEventListener("abort", () => { if (i.src.startsWith("blob:")) URL.revokeObjectURL(i.src); else if (!i.isConnected) i.src = ""; });
  while (!i.naturalWidth && !i.complete) await new Promise((r) => setTimeout(r, 8)); // the size stands at the start of the file
  const w = i.naturalWidth, h = i.naturalHeight, how = /\.gif(\?|$)/i.test(u) ? undefined : shorter(w, h);
  if (!w || stop.aborted) throw new Error("no picture");
  sized(w);
  if (how) i.src = "";
  // An address that gives no bytes to a page: the browser shows the file as it is.
  const less = how && (await fetch(u, { signal: stop }).then(async (r) => (r.ok ? smaller(await r.blob(), how) : undefined)).catch(() => undefined));
  if (stop.aborted) throw new Error("not wanted");
  if (how) i.src = less?.out ? URL.createObjectURL(less.out) : u;
  if (less?.tiny) tinies.set(i, less.tiny);
  await i.decode();
  return { el: i, w, h, less: !!less?.out };
}
/** Reads it now, or gives the one that is read already. Undefined: it cannot be shown. */
export function hold(u: string): Promise<Full | undefined> {
  const had = held.get(u);
  if (had) return had.coming;
  const me: Held = { wide: 0, stop: new AbortController(), coming: Promise.resolve(undefined) };
  held.set(u, me);
  me.coming = read(u, me.stop.signal, (w) => (me.wide = w)).then((f) => (me.full = f), () => { if (held.get(u) === me) held.delete(u); return undefined; });
  return me.coming;
}
const shown = new Map<string, number>(); // by how many large views on the page
/** A large view shows this one or waits for it: two can stand side by side, and what one of them reads ahead never stops the other. Returns the end of it. */
export function need(u: string) {
  shown.set(u, (shown.get(u) ?? 0) + 1);
  return () => { const n = shown.get(u)! - 1; if (n) shown.set(u, n); else shown.delete(u); };
}
let turn = 0;
/** Keeps these, what a large view shows, and no others, and reads the ones that are missing, one after the other. */
export async function ahead(want: string[]) {
  const me = ++turn, { drop, load } = change(held.keys(), want, shown);
  for (const u of drop) { held.get(u)!.stop.abort(); held.delete(u); } // one that is read may still be on the screen: it stays there
  for (const u of load) { if (me !== turn) return; await hold(u); }
}
export const holds = (u: string) => held.has(u);
/** The picture itself when it is read: it can stand in the page in this very frame. */
export const hereOf = (u: string) => held.get(u)?.full;
/** How wide a picture is that loads or is loaded here, in pixels: 0 while nobody knows. */
export const wideOf = (u: string) => held.get(u)?.wide ?? 0;
