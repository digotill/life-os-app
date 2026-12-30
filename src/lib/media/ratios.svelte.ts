// Remembers each picture's width / height (by its preview key) so the thumbnail grid can lay out rows before the images load, and how wide
// a small one is, so it never stands larger than it is.
import { newestOf } from "$lib/quota";

const MOST = 60_000; // kept for the next start: all of 200,000 photos would fill the 5 MB that the whole app has
const LARGE = 3000; // px: wider ones fill every window, their width says nothing
export function ratios(storeKey: string) {
  let m: Record<string, number> = {};
  try { m = JSON.parse(localStorage.getItem(storeKey) ?? "{}") ?? {}; } catch { /* start empty */ }
  let wides: Record<string, number> = {};
  try { wides = JSON.parse(localStorage.getItem(`${storeKey}.wide`) ?? "{}") ?? {}; } catch { /* start empty */ }
  let ver = $state(0);
  let timer: ReturnType<typeof setTimeout> | undefined, saver: ReturnType<typeof setTimeout> | undefined, wideSaver: ReturnType<typeof setTimeout> | undefined;
  return {
    /** Changes when any ratio changes; read it inside a derived to follow the store. */
    get ver() { return ver; },
    get: (key: string) => m[key],
    /** How wide the full picture is in pixels, when it is a small one and somebody saw it before. */
    wide: (key: string) => wides[key] ?? 0,
    setWide(key: string, w: number) {
      if (!(w > 0) || w >= LARGE || wides[key] === w) return;
      wides[key] = w;
      clearTimeout(wideSaver); wideSaver = setTimeout(() => { try { localStorage.setItem(`${storeKey}.wide`, JSON.stringify(wides)); } catch { /* full: it is learned again */ } }, 1500);
    },
    set(key: string, r: number) {
      r = Math.round(r * 1000) / 1000;
      if (!(r > 0) || Math.abs((m[key] ?? 0) - r) < r / 100) return; // a sharper preview is a hair wider or lower: no row moves for that
      m[key] = r;
      timer ??= setTimeout(() => { // one update per 200 ms, however many images loaded
        timer = undefined; ver++;
      }, 200);
      // 30,000 photos make a text of 1 MB, so it is written once he stops scrolling, not five times a second.
      clearTimeout(saver); saver = setTimeout(() => { try { localStorage.setItem(storeKey, JSON.stringify(newestOf(m, MOST))); } catch { /* full: the ratios are rebuilt as images load */ } }, 1500);
    },
  };
}
export type Ratios = ReturnType<typeof ratios>;
