// The lists of the media pages: read early, and read again when one of them changes.

/** Lists read as soon as the page's code is here. The layout loads the code of every page in idle time after the start, so a
    first visit has its titles in its first frame, and reads them again behind it. */
const got = new Map<string, unknown>(), due = new Map<string, Promise<unknown>>();

/** Call it in the module script of a page, once for each list. Two pages that show the same list read it once. */
export function early<T>(key: string, read: () => Promise<T>) {
  if (typeof window === "undefined" || got.has(key) || due.has(key)) return;
  const p = read();
  due.set(key, p);
  p.then((v) => { if (due.get(key) === p) got.set(key, v); }, () => {}).finally(() => { if (due.get(key) === p) due.delete(key); });
}
/** What was read early, for a page that has nothing of its own yet. */
export const earlyList = <T>(key: string) => got.get(key) as T | undefined;
/** Takes an early list away: a file in it was hidden. */
export const dropEarly = (key: string) => { got.delete(key); due.delete(key); };
/** The first read of a page: the early one when it still runs, as on the page the app opens with. */
export const firstRead = <T>(key: string, read: () => Promise<T>) => (due.get(key) as Promise<T> | undefined) ?? read();

/** A list file changed here: what shows the same file on this page reads it again. It was the window's own `focus`, and that
    looks through every folder too. */
export const listsChanged = () => window.dispatchEvent(new Event("medialists"));
/** Runs `go` when a list changed on this page, and `back` when he comes back to the window. Returns the way to stop. */
export function onLists(go: () => void, back = go) {
  window.addEventListener("medialists", go);
  window.addEventListener("focus", back);
  return () => { window.removeEventListener("medialists", go); window.removeEventListener("focus", back); };
}
