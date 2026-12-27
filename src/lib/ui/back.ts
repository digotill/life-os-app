// Android's Back (and Escape) closes what is open before it leaves the page. In a component:
//   $effect(() => (open ? onBack(() => (open = false)) : undefined));
// The one opened last closes first. Call what it returns when the thing closes another way; an effect does that itself.
// A close that gives false (a save that failed) keeps the thing open, and the next Back asks it again.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { here } from "../shell/here.ts";
type Watcher = { onclose: (() => void) | null; destroy(): void };

export function onBack(close: () => unknown): () => void {
  const Close = (globalThis as { CloseWatcher?: new () => Watcher }).CloseWatcher;
  if (!Close) return () => {}; // a browser without it: Back leaves the page, as before
  const page = here();
  let w: Watcher, off = false;
  const arm = () => { w = new Close(); w.onclose = async () => { if ((page?.quiet || (await close()) === false) && !off) arm(); }; }; // a watcher works once
  arm();
  // With two pages open the active one takes Escape (`quiet`). The watcher of a page that waits behind another one would take the Escape of that one.
  const rest = page?.leaves(() => { w.destroy(); return () => { if (!off) arm(); }; });
  return () => { off = true; rest?.(); w.destroy(); };
}
