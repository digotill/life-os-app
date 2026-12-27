// The page a part of the app belongs to (keep.svelte.ts). On its own, so that what only asks this can be tested without the app.
import { getContext, setContext } from "svelte";
import type { Kept } from "./keep.svelte";

const KEY = "page";
export const isPage = (page: Kept) => setContext(KEY, page);
/** The page this part belongs to, undefined for the frame of the app. Ask it while a component starts or in its `$effect`. */
export function here(): Kept | undefined {
  try { return getContext<Kept | undefined>(KEY); } catch { return undefined; } // no component runs
}
/** The path of the half this page stands in. */
export const pathOf = (page: Kept | undefined) => ((page?.on && page.at?.url) || location).pathname;
/** The same, and null when no component runs, such as in a press. */
export function asked(): Kept | undefined | null {
  try { return getContext<Kept | undefined>(KEY); } catch { return null; }
}
