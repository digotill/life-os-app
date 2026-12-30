// The colours of a cover: read once from the picture and kept, so a page can wear them from its first paint.
import { posterOf, coversReady } from "./covers.svelte";
import { slug } from "./cover-logic";
import { pair, vars } from "./tint-logic";
import { schemeIsDark } from "$lib/theme.svelte";

const KEY = "cover.tints";
type Kept = Record<string, [src: string, vars: string]>;
const load = (): Kept => { try { return JSON.parse(localStorage.getItem(KEY) ?? "{}") ?? {}; } catch { return {}; } };
const store = $state<{ map: Kept }>({ map: load() });
const asked = new Set<string>(); // being read now, or would not load

/** The two colours of a picture, none for a grey one. Kept nowhere. */
export async function pairOf(src: string) {
  const img = new Image();
  img.crossOrigin = "anonymous"; // the app's file server allows it; without this the canvas gives no pixels
  img.src = src;
  await img.decode();
  const g = new OffscreenCanvas(32, 48).getContext("2d", { willReadFrequently: true })!;
  g.drawImage(img, 0, 0, 32, 48);
  return pair(g.getImageData(0, 0, 32, 48).data);
}
/** The same as palette variables, "" for a grey one. */
export const read = async (src: string) => vars(await pairOf(src));

/** The palette variables for a title's cover, for a `style`: "" while it has none, or when it is grey. `art` is a picture to use when there is no cover. */
export function tintOf(title: string, art = ""): string {
  if (!title) return "";
  const id = slug(title), src = posterOf(title) || art, had = store.map[id];
  if (src && had?.[0] !== src && !asked.has(src)) {
    asked.add(src);
    read(src).then((v) => {
      asked.delete(src);
      store.map[id] = [src, v];
      // a picture held in the link itself is too long to keep; its saved file is read again
      try { localStorage.setItem(KEY, JSON.stringify(Object.fromEntries(Object.entries(store.map).filter(([, [s]]) => s.length < 1000)))); } catch { /* full: read again next time */ }
    }, () => {});
  }
  return (src || !coversReady()) && had ? had[1] : "";
}

/** `data-scheme` for an element that wears a tint: app.css makes every colour there again from the tint. */
export const schemeOf = (tint: string) => (tint ? (schemeIsDark() ? "dark" : "light") : undefined);
