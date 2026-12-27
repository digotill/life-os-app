// + New in the top bar opens a page as `<page>?new=<time>`. The page calls this to open its create form,
// then the mark is dropped from the address, so a reload or a later visit opens nothing.
import { page } from "$app/state";
import { goto } from "$app/navigation";
import { untrack } from "svelte";

export const opensOnNew = (open: () => void) => opensAt("new", open);

/** The same for one thing of a page, such as `/notes?note=Gift%20ideas`. */
export function opensAt(name: string, open: (value: string) => void) {
  $effect(() => {
    const v = page.url.searchParams.get(name);
    if (v === null) return;
    untrack(() => open(v));
    goto(page.url.pathname, { replaceState: true, keepFocus: true, noScroll: true });
  });
}
