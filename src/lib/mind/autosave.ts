// Debounced saves that run one at a time, so a slow write never overlaps the next and a new note is made once.
import { beforeNavigate } from "$app/navigation";
import { here, leaves, shows, type Kept } from "$lib/shell/keep.svelte";
import { selfSaving } from "$lib/shell/typed";
import { undo } from "$lib/undo.svelte";

// What holds typed text that may not be in its file yet: a saver with an edit, of any page, and an open row editor with the page it is on.
const held = new Map<() => Promise<unknown>, Kept | undefined>();
/** Every such text is saved now. False when one did not reach its file: keep the page and its text.
    An editor on a page that waits behind another one is left out: its half edit is not done, and is still there on the way back.
    `too` takes those along: the window closes, and there is no way back. */
export const saveAll = async (too = false) => (await Promise.all([...held].filter(([, page]) => too || shows(page)).map(async ([f]) => f().catch(() => false)))).every((ok) => ok !== false);
/** Adds an editor to `saveAll` until the returned function is called. Call it in an `$effect`. `save` resolves false when it failed. */
export const hold = (save: () => Promise<unknown>) => (held.set(save, here()), () => void held.delete(save));
/** An editor is open on such a page. */
export const openEdit = (on: (page: Kept | undefined) => boolean) => [...held.values()].some(on);

/** How long a page that is gone waits before it tries again to save what it still has. */
const AGAIN = [2000, 5000, 10_000, 30_000];

/** `save` resolves false when the text did not reach its file. Then the page keeps the text and cannot be left. Call this while the page is made.
    `ms` without typing starts a save, and `most` ms after the first letter one starts anyway: typing without a pause is saved too. */
export function autosave(save: () => Promise<unknown>, ms = 700, most = 5000) {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let first = 0; // when the oldest edit that waits was made
  let chain: Promise<unknown> = Promise.resolve();
  let failed = false; // the last save did not reach its file
  let away = false; // its page waits behind another one: it saves like a page that is gone, and holds nobody up
  const stop = () => { clearTimeout(timer); timer = undefined; first = 0; };
  const run = () => (chain = chain.then(save).catch(() => false).then((ok) => { failed = ok === false; return ok; }));
  /** Saves now if an edit is waiting or the last save failed. Resolves when every save so far is done, false when the text is not in its file. */
  const flush = () => { if (timer !== undefined || failed) { stop(); run(); } return chain; };
  beforeNavigate((n) => {
    if (!failed || away || n.willUnload || n.to?.route.id === n.from?.route.id) return;
    n.cancel();
    undo.problem = "Not saved yet";
    flush();
  });
  const self = {
    queue() {
      const field = typeof document === "undefined" ? null : document.activeElement;
      if (field) selfSaving.add(field);
      held.set(flush, undefined);
      const now = Date.now();
      first ||= now;
      clearTimeout(timer);
      timer = setTimeout(() => { stop(); run(); }, Math.max(0, Math.min(ms, first + most - now)));
    },
    flush,
    /** The typed text goes on purpose: nothing of it is saved any more. */
    drop() { stop(); failed = false; chain = chain.then(() => { failed = false; }); },
    /** The page goes away: saves what waits, and tries again until it is in its file. Only then it leaves `saveAll`. */
    async done(tries = 0) {
      const ok = await flush();
      if (ok !== false) { held.delete(flush); return; }
      if (!tries) undo.problem = "Not saved yet. Trying again.";
      setTimeout(() => self.done(tries + 1), AGAIN[Math.min(tries, AGAIN.length - 1)]);
    },
  };
  leaves(() => { away = true; self.done(); return () => { away = false; }; });
  return self;
}
