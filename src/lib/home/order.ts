// Writes that keep the order they were pressed in. No Svelte or Tauri here: node tests read this file.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { saving } from "../run.ts";

/** Runs one write after the other. The files are read again after the last one that waits, or after an error, so five
    quick ticks do not flicker back. As `attempt` in lib/run.ts, it gives true when the write worked. */
export function inOrder(reload: () => unknown, show: (message: string) => void) {
  let last: Promise<unknown> = Promise.resolve(), waiting = 0;
  return (write: () => Promise<unknown>): Promise<boolean> => {
    waiting++;
    const p = last.then(async () => {
      let err = "";
      try { await saving(write()); } catch (e) { err = String(e); }
      waiting--;
      if (!waiting || err) await reload();
      if (err) show(err);
      return !err;
    });
    last = p;
    return saving(p);
  };
}
