// The page of each address, straight from its file and beside the router. SvelteKit shows one address at a time; with this a second page
// can stand in the window (split.svelte.ts). The code is the same file the router loads, so nothing is read twice.
import type { Component, Snippet } from "svelte";

type File<T> = Record<string, () => Promise<{ default: T }>>;
type Page = Component<Record<string, never>>;
type Frame = Component<{ children: Snippet }>;
/** A page, and the frame its area puts round it, such as the Calendar's. */
export type Own = { Page: Page; Frame?: Frame };

const PAGES = import.meta.glob("/src/routes/**/+page.svelte") as File<Page>;
const FRAMES = import.meta.glob("/src/routes/*/**/+layout.svelte") as File<Frame>;
const idOf = (file: string) => file.replace("/src/routes", "").replace(/\/\+(page|layout)\.svelte$/, "") || "/";
const pages = new Map(Object.entries(PAGES).map(([f, get]) => [idOf(f), get]));
const frames = new Map(Object.entries(FRAMES).map(([f, get]) => [idOf(f), get]));

const ready = new Map<string, Own>();
/** The page of a route, once `readyOwn` has read it. */
export const ownOf = (id: string) => ready.get(id);
/** Reads the code of a route's page. The layout's `load` asks for it, so it is there before the page is built. */
export async function readyOwn(id: string | null): Promise<void> {
  const get = id && !ready.has(id) ? pages.get(id) : undefined;
  if (!id || !get) return;
  try {
    const frame = [...frames].find(([at]) => id.startsWith(at + "/"))?.[1];
    const [page, round] = await Promise.all([get(), frame?.()]);
    ready.set(id, { Page: page.default, Frame: round?.default });
  } catch { /* the router says what is wrong, and shows its own copy */ }
}
