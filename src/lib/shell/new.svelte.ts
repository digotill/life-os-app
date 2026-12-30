// "new trip" in the one field (shell/Search.svelte) opens a page as `<page>?new=<time>`. The page calls this to open its create form,
// then the mark is dropped from the address, so a reload or a later visit opens nothing.
import { navigating, page } from "$app/state";
import { goto } from "$app/navigation";
import { untrack } from "svelte";

/** Another page was pressed while this one still comes in. A `goto` of this page would take that press away. */
export const onTheWay = () => untrack(() => !!navigating.to && navigating.to.url.pathname !== page.url.pathname);
/** Takes the mark off the address of this page. */
export function tidy() { if (!onTheWay()) goto(untrack(() => page.url.pathname), { replaceState: true, keepFocus: true, noScroll: true }); }

export const opensOnNew = (open: () => void) => opensAt("new", open);

/** The same for one thing of a page, such as `/notes?note=Gift%20ideas`. */
export function opensAt(name: string, open: (value: string) => void) {
  $effect(() => {
    const v = page.url.searchParams.get(name);
    if (v === null) return;
    untrack(() => open(v));
    tidy();
  });
}
