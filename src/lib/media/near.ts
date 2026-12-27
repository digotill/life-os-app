import { inBox } from "$lib/shell/keep.svelte";

/** Calls `go` once when the element comes within a screen of the view. */
export function near(node: HTMLElement, go: () => void) {
  let came = false;
  inBox(() => node, (root) => {
    if (came) return;
    const io = new IntersectionObserver((es) => { if (es.some((e) => e.isIntersecting)) { came = true; io.disconnect(); go(); } }, { root, rootMargin: "900px" });
    io.observe(node);
    return () => io.disconnect();
  });
}
