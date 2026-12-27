// The pictures on the first screen of each page, loaded and decoded before it shows: when the pointer rests on its tab,
// on the press, and in idle time after the start. Each page's list is noted as it is left, so no page has to say what it has.

// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { roomOf } from "./half-place.ts";

const KEY = "page.pics", MOST = 16;
const load = (): Record<string, string[]> => { try { return JSON.parse(localStorage.getItem(KEY) ?? "{}") ?? {}; } catch { return {}; } };
let seen: Record<string, string[]> | undefined;
const held = new Map<string, HTMLImageElement>(); // kept, so the web view does not let them go


function decode(url: string) {
  let i = held.get(url);
  if (!i) { i = new Image(); i.src = url; held.set(url, i); }
  return i.decode().catch(() => { held.delete(url); });
}
/** A picture of this laptop. One from the internet waits until its page shows. */
export const local = (url: string, host = location.hostname) => { try { const h = new URL(url, `http://${host}`).hostname; return h === host || h === "asset.localhost"; } catch { return false; } };
/** Decodes what was on the first screen of `path` last time; resolves when it is ready. */
export const readyPage = (path: string, most = MOST) => Promise.all(((seen ??= load())[path] ?? []).filter((u) => local(u)).slice(0, most).map(decode));

/** On the first screen of a scroller: its top edge above the fold when the scroller is at the top, and not off to a side. */
export const onFirstScreen = (r: { top: number; left: number; right: number; width: number }, scrolled: number, w: number, h: number) =>
  r.width > 0 && r.top + scrolled < h && r.left < w && r.right > 0;

/** Call as a page is left: notes its pictures. */
export function notePage(path: string, main: HTMLElement) {
  const { w, h } = roomOf(main), urls = [...main.querySelectorAll<HTMLElement>("img")]
    // asked first: measuring a picture in a part that is not drawn (content-visibility) would lay that part out
    .filter((e) => e.checkVisibility({ contentVisibilityAuto: true }) && onFirstScreen(e.getBoundingClientRect(), main.scrollTop, w, h))
    .map((e) => e.getAttribute("src") ?? "")
    .filter((u) => u && u.length < 500); // a picture held in the link itself is too long to keep
  seen ??= load();
  if (urls.length) seen[path] = [...new Set(urls)].slice(0, MOST);
  else delete seen[path];
  try { localStorage.setItem(KEY, JSON.stringify(seen)); } catch { /* full: noted again next time */ }
}
