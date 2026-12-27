import { here } from "$lib/shell/keep.svelte";

/** Moves a node out of the page, so a layer over it is not trapped in a box that scrolls or moves. It goes to the page's own layers:
    they are left and come back with the page. A page behind the PIN is never kept, and a part of the frame has no page: then to <body>. In a half of the window every page has
    its own layers, or the node would lie over the other half. */
export function portal(node: HTMLElement) {
  const page = here();
  (page && (!page.never || page.into) ? page.layers : document.body).append(node);
  return { destroy: () => node.remove() };
}
