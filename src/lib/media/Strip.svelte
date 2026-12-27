<!-- A chapter as one long strip, for webtoons: each page under the one before, with no gap between them, and the finger, the wheel or a
     key moves it. Only the pages near the window hold a picture; the others keep their height, so the strip never jumps. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { near, pageUnder } from "./strip-logic";

  let { count, page, load, onpage, after = "", onafter }: {
    count: number; /** where it opens, from 0 */ page: number; load: (n: number) => Promise<HTMLImageElement>; /** the page in front of him changed */ onpage: (n: number) => void;
    /** the name of the next chapter, "" for none */ after?: string; onafter: () => void;
  } = $props();
  let box = $state<HTMLElement>();
  let at = $state(untrack(() => page));
  let shape = $state<number[]>([]); // the height of each page he came near, for a width of 1
  let pics = $state.raw<Record<number, string>>({}), bad = $state<Record<number, true>>({});
  const guess = $derived.by(() => { const seen = shape.filter(Boolean); return seen.length ? seen.reduce((a, b) => a + b, 0) / seen.length : 1.5; });

  $effect(() => {
    const want = near(at, count);
    untrack(() => {
      pics = Object.fromEntries(Object.entries(pics).filter(([k]) => want.includes(+k)));
      for (const k of want) if (!pics[k]) load(k).then((i) => { delete bad[k]; shape[k] = i.naturalHeight / i.naturalWidth; if (near(at, count).includes(k)) pics = { ...pics, [k]: i.src }; }, () => (bad[k] = true));
    });
  });
  const tops = () => [...box!.querySelectorAll<HTMLElement>(".leaf")].map((e) => e.offsetTop);
  onMount(() => { if (at) box!.scrollTop = tops()[at]; });

  let due = 0;
  function scrolled() {
    due ||= requestAnimationFrame(() => {
      due = 0;
      if (!box) return;
      const n = box.scrollTop + box.clientHeight >= box.scrollHeight - 4 ? count - 1 : pageUnder(tops(), box.scrollTop + box.clientHeight * 0.4);
      if (n !== at) { at = n; onpage(n); }
    });
  }
  /** Moves by a share of the window, or to the top of the page before or after. False when there is no more strip that way. */
  export function move(by: number | "page", dir: 1 | -1, fast = false): boolean {
    const el = box!, end = dir > 0 ? el.scrollTop + el.clientHeight >= el.scrollHeight - 4 : el.scrollTop <= 0;
    if (end) return false;
    const to = by === "page" ? (dir < 0 && el.scrollTop - tops()[at] > 40 ? tops()[at] : (tops()[at + dir] ?? (dir > 0 ? el.scrollHeight : 0))) : el.scrollTop + dir * by * el.clientHeight;
    el.scrollTo({ top: to, behavior: fast ? "instant" : "smooth" });
    return true;
  }
  export const jump = (end: boolean) => box!.scrollTo({ top: end ? box!.scrollHeight : 0, behavior: "instant" });
</script>

<div class="strip" data-nohold bind:this={box} onscroll={scrolled}>
  {#each { length: count } as _, k (k)}
    <div class="leaf" style:aspect-ratio="1 / {shape[k] ?? guess}">
      {#if pics[k]}<img src={pics[k]} alt="Page {k + 1}" draggable="false" />{:else if bad[k]}<p>This page could not be shown.</p>{/if}
    </div>
  {/each}
  <div class="end">{#if after}<button class="btn pri" onclick={onafter}>Next: {after}</button>{:else}<p>That was the last page.</p>{/if}</div>
</div>

<style>
  .strip { position: absolute; inset: 0; overflow: hidden auto; overscroll-behavior: contain; touch-action: pan-y; }
  .leaf { position: relative; width: min(760px, 100%); margin: 0 auto; background: color-mix(in srgb, var(--ink) 5%, transparent); }
  img { position: absolute; inset: 0; width: 100%; height: 100%; user-select: none; }
  p { margin: 0; padding: 24px; text-align: center; color: var(--ink-soft); }
  .end { display: grid; place-items: center; min-height: 40vh; }
</style>
