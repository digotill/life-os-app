<!-- A list of any length: only the rows near the window are built. The rows stand in parts of 40. A part that is far away is an empty box of the
     height it had, or `tall` for each row before it was ever seen, so the scroll bar and every place stay as they are. Rows may differ in height.
     For rows under each other. A wall with columns builds on with media/near.ts instead. -->
<script lang="ts" generics="T">
  import type { Snippet } from "svelte";
  import { inBox } from "$lib/shell/keep.svelte";
  import { parts, SIZE } from "./lots";

  let { list, key, tall, first = true, want = [], within, row }: {
    list: T[]; key: (x: T, i: number) => unknown; /** about how high a row is, in px */ tall: number;
    /** the first rows are there at once */ first?: boolean; /** the places of rows that must be there however far away, such as one that is being typed in. -1 is none */ want?: number[]; /** the box that scrolls it, when that is not the page */ within?: HTMLElement; row: Snippet<[T, number]>;
  } = $props();

  // svelte-ignore state_referenced_locally
  let seen = $state.raw(new Set(first ? [0] : [])); // the parts near the window
  const heights: number[] = [];
  const all = $derived(parts(list));
  const held = $derived(new Set(want.map((i) => Math.floor(i / SIZE))));
  let box = $state<HTMLElement>(), io = $state.raw<IntersectionObserver>();
  inBox(() => box, (root) => {
    const look = new IntersectionObserver((es) => {
      const next = new Set(seen);
      for (const e of es) {
        const n = +(e.target as HTMLElement).dataset.lot!, h = e.boundingClientRect.height;
        if (e.isIntersecting) next.add(n);
        else if (h && e.rootBounds?.height && !e.target.contains(document.activeElement)) { heights[n] = h; next.delete(n); } // a page that is put away has no height: it stays as it is
      }
      seen = next;
    }, { root: within ?? root, rootMargin: "900px" });
    io = look;
    return () => look.disconnect();
  });
  const watch = (el: HTMLElement) => { $effect(() => { const i = io; i?.observe(el); return () => i?.unobserve(el); }); };
</script>

<div bind:this={box} role="presentation">
  {#each all as part, n (n)}
    {@const there = seen.has(n) || held.has(n)}
    <div data-lot={n} role="presentation" use:watch style:height={there ? undefined : `${heights[n] ?? part.length * tall}px`}>
      {#if there}{#each part as x, i (key(x, n * SIZE + i))}{@render row(x, n * SIZE + i)}{/each}{/if}
    </div>
  {/each}
</div>
