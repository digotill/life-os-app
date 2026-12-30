// Runs a write, reloads, then shows a write error, so the reload cannot clear it. Returns true when the write worked.
export function attempt(write: () => Promise<unknown>, reload: () => unknown, show: (message: string) => void): Promise<boolean> {
  const wrote = (async () => { try { await write(); return ""; } catch (e) { return String(e) || "Not saved"; } })();
  saving(wrote.then((err) => !err));
  return wrote.then(async (err) => {
    await reload();
    if (err) show(err);
    return !err;
  });
}

// ---- The writes that are under way. The window closes after them (shell/closing.ts). ----

const under = new Set<Promise<boolean>>(), ears = new Set<() => void>();
/** `run` after each write that reached its file. */
export const onSaved = (run: () => void) => { ears.add(run); return () => void ears.delete(run); };
/** Notes a write until it is done, and gives it back. One that rejects or says false did not reach its file. */
export function saving<T>(write: Promise<T>): Promise<T> {
  const ok = write.then((v) => v !== false, () => false);
  under.add(ok);
  ok.then((v) => { under.delete(ok); if (v) for (const f of ears) f(); });
  return write;
}
/** Every write is done, also one that began meanwhile. False when one of them failed. */
export async function saved(): Promise<boolean> {
  let all = true;
  while (under.size) all = (await Promise.all(under)).every(Boolean) && all;
  return all;
}

/** For a delete that goes at one press: the second press of a double click would hit what moved into its place. */
export const oneClick = (run: () => unknown) => (e: MouseEvent) => { if (e.detail < 2) run(); };

// Svelte's `autofocus` only focuses when nothing else has focus, so a form opened by a button click never got it.
export function takeFocus(el: HTMLElement, on = true) { if (on) el.focus(); }
