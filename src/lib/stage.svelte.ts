// Mounts a long list over a few frames. A page swap renders the page while the old one is frozen, so a big
// page there stalls the animation; this keeps each frame's share small. Call it while a component starts.
/** `n` counts up from `first` to `total`, `step` per frame, starting one frame after the component mounts. */
export function staged(total: () => number, first: number, step: number) {
  let n = $state(first);
  $effect(() => {
    const t = total();
    let id = 0;
    const tick = () => {
      if (n < t && document.documentElement.dataset.stands !== undefined) id = requestAnimationFrame(tick); // the page glides in: the rest comes after
      else if (n < t) { n = Math.min(t, n + step); id = requestAnimationFrame(tick); }
    };
    id = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(id);
  });
  return { get n() { return n; } };
}
