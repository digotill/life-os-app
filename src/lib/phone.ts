// Phone size is one width for the whole app. CSS writes the same query by hand: @media (max-width: 720px).
import { MediaQuery } from "svelte/reactivity";
import { here } from "./shell/here";
import { SIDE } from "./shell/split-logic";
export const phone = new MediaQuery("max-width: 720px");
/** The window is at least `px` wide. For a page in a half that is a window in which it stands alone as wide as there, beside the sidebar of
    224 px. Call it while a component is made. */
export function wider(px: number): { readonly current: boolean } {
  const all = new MediaQuery(`min-width: ${px}px`), page = here();
  return { get current() { return page?.half ? page.half + SIDE >= px : all.current; } };
}
/** True in the app on a paired phone, whatever its width: only the laptop can start a game, download or convert (link/table.rs has the list). */
export const onPhone = () => typeof document !== "undefined" && "web" in document.documentElement.dataset;
