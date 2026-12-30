// The screen stays on while a page needs it, such as a recipe that is being cooked. The lock belongs to the page: when the app stops or crashes,
// Windows and Android take it back by themselves. No Tauri or $lib imports, so `npm test` runs it.
type Lock = { released?: boolean; release: () => Promise<unknown> };

/** Asks for the screen to stay on, and again each time the window comes back, as a hidden window loses it.
    `tell` hears if it is on. Returns what ends it, also when the answer comes after the end. */
export function stayAwake(tell: (on: boolean) => void = () => {}, ask: () => Promise<Lock> | undefined = () => navigator.wakeLock?.request("screen"), doc: Pick<Document, "visibilityState" | "addEventListener" | "removeEventListener"> = document) {
  let lock: Lock | null = null, open = true, asking = false;
  const drop = (l: Lock | null) => { l?.release().catch(() => {}); };
  async function take() {
    if (!open || asking || doc.visibilityState !== "visible" || (lock && !lock.released)) return;
    asking = true;
    const got = await Promise.resolve(ask()).catch(() => undefined);
    asking = false;
    if (!open) return drop(got ?? null);
    lock = got ?? null;
    tell(!!lock);
  }
  doc.addEventListener("visibilitychange", take);
  take();
  return () => { open = false; doc.removeEventListener("visibilitychange", take); drop(lock); lock = null; };
}
