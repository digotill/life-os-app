<!-- All of the bin on one long page: a section under a section, each with its heading, a wall of pictures or rows. Only the cells near
     the screen are built, and where each one stands is a plain sum (`stand` in bin-logic.ts), so 20,000 things open like 200. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { tick, untrack } from "svelte";
  import { inBox } from "$lib/shell/keep.svelte";
  import { Slowly } from "$lib/ui/slowly.svelte";
  import Waiting from "$lib/ui/Waiting.svelte";
  import { inSight, readAt, spot, stand, type Sec, type Thing } from "./bin-logic";

  let { secs, head, cell, glide = false, bar, at = $bindable("") }: {
    secs: Sec[]; head: Snippet<[Sec]>;
    /** the thing, its place among all that shows, and its section */
    cell: Snippet<[Thing, number, Sec]>;
    /** the cells that stay move to their new place */
    glide?: boolean;
    /** the sticky row with the names of the sections: what is read stands under it */
    bar?: HTMLElement;
    /** the section that is being read */
    at?: string;
  } = $props();

  let el: HTMLElement, box: HTMLElement | null = null;
  let width = $state(0), top = $state(0), high = $state(1000);
  let first = $state(96); // how far under the top the page can be read: under the row with the names
  const all = $derived(stand(secs, width || 1000));
  const slowly = new Slowly(700, 300, () => soon()); // px of cells above and below the screen
  const view = $derived(all.at.map((s) => { const [a, b] = inSight(s, top - slowly.over, top + high + slowly.over); return { s, a, things: s.sec.items.slice(a, b) }; }));
  const tiles = () => view.flatMap(({ s, a, things }) => things.map((t, k) => { const { y } = spot(s, a + k); return { key: t.key, top: y, bottom: y + s.h }; }));
  // A picture stands as its box, a row as one a little lower than the row.
  const plain = $derived(slowly.plain.size ? view.flatMap(({ s, a, things }) => things.flatMap((t, k) => {
    if (!slowly.plain.has(t.key)) return [];
    const { x, y } = spot(s, a + k);
    return [{ top: y, h: s.sec.wall ? (s.w * 3) / 4 : s.h - 6, cells: [{ i: k, x, w: s.w }] }];
  })) : []);
  $effect(() => { at = readAt(all.at, top + first + 24)?.sec.id ?? ""; });

  const above = () => box!.getBoundingClientRect().top - el.getBoundingClientRect().top;
  function measure() { if (!box || !el?.isConnected) return; top = above(); high = box.clientHeight; slowly.build(box, tiles, top, high); }
  $effect(() => { void width; if (bar) first = parseFloat(getComputedStyle(bar).top) + bar.offsetHeight + 14; });
  let frame = 0;
  const soon = () => { frame ||= requestAnimationFrame(() => { frame = 0; measure(); }); };
  const scrolled = () => { slowly.scrolled(tiles); soon(); };
  inBox(() => el, (main) => {
    box = main ?? document.documentElement;
    const ro = new ResizeObserver(() => { width = Math.floor(el.clientWidth); soon(); });
    ro.observe(el); ro.observe(box);
    box.addEventListener("scroll", scrolled, { passive: true });
    width = Math.floor(el.clientWidth);
    untrack(measure);
    return () => { ro.disconnect(); box?.removeEventListener("scroll", scrolled); cancelAnimationFrame(frame); frame = 0; };
  });
  // What stands above the wall can grow and shrink, such as the line of the private things.
  $effect(() => { void secs; soon(); });

  const placeIn = (key: string) => { for (const s of all.at) { const i = s.sec.items.findIndex((t) => t.key === key); if (i >= 0) return { s, y: spot(s, i).y }; } };
  /** The page goes to a section, under the bar with the names. */
  export function jump(id: string) {
    const s = all.at.find((x) => x.sec.id === id);
    if (!s || !box) return;
    box.scrollTop += s.top - above() - first;
    slowly.whole();
    measure();
  }
  /** Scrolls only when the thing is not on the screen: it comes to the middle, and is built. */
  export async function show(key: string) {
    const p = placeIn(key);
    if (!p || !box) return;
    const y = p.y - above();
    if (y < first || y + p.s.h > box.clientHeight) { box.scrollTop += y - (box.clientHeight - p.s.h) / 2; slowly.whole(); measure(); }
    await tick();
  }
  /** Before another list comes: what is on the screen keeps its place. Call what it gives when the new one is drawn. */
  export function hold() {
    if (!box || top <= 0) return () => {};
    const s = all.at.findLast((x) => x.body <= top + first), t = s?.sec.items[inSight(s, top + first, top + first + s.step)[0]], was = t && placeIn(t.key)?.y;
    return () => { const now = t && placeIn(t.key)?.y; if (now !== undefined && was !== undefined && now !== was) { box!.scrollTop += now - was; measure(); } };
  }
</script>

<!-- data-still: the page's glides (ui/glides.ts) would take a cell that keeps its place in the window for one that moved. -->
<div class="long" class:glide data-still bind:this={el} style:height="{all.total}px">
  {#each view as { s, a, things } (s.sec.id)}
    <section aria-labelledby="bin-{s.sec.id}">
      <div class="head" style:transform="translateY({s.top}px)">{@render head(s.sec)}</div>
      <ul>
        {#each things as t, k (t.key)}
          {@const p = spot(s, a + k)}
          {#if !slowly.plain.has(t.key)}<li style:width="{s.w}px" style:height="{s.h}px" style:transform="translate({p.x}px, {p.y}px)" aria-setsize={s.sec.items.length} aria-posinset={a + k + 1}>{@render cell(t, s.from + a + k, s.sec)}</li>{/if}
        {/each}
      </ul>
    </section>
  {/each}
  <Waiting rows={plain} />
</div>

<style>
  .long { position: relative; }
  .head { position: absolute; top: 0; left: 0; right: 0; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { position: absolute; top: 0; left: 0; }
  .glide :is(li, .head) { transition: transform 260ms var(--ease-out); }
</style>
