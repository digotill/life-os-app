<!-- Holds the place of content that is still loading, in the card's own colour. Put it where the content will be:
     {#if loaded}...{:else}<Skeleton id="habits" lines={4} />{/if}
     When it goes, the text that takes its place settles from mixed letters (settle.ts). With an `id` it remembers how tall the
     content was, so the next load holds the exact space. `cards` draws that many cards instead of lines inside one. -->
<script module lang="ts">
  const WIDTHS = [62, 84, 48, 73, 56, 80];
</script>

<script lang="ts">
  import { tick } from "svelte";
  import { settle, textsOf } from "$lib/settle";
  import { tallOf, noteTall } from "./hold";

  let { id = "", lines = 3, h = 0, stat = false, cards = 0, min = 260 }: { id?: string; lines?: number; h?: number; stat?: boolean; cards?: number; min?: number } = $props();
  // svelte-ignore state_referenced_locally
  const height = tallOf(id) || h; // read once: it must not change while it shows
  // svelte-ignore state_referenced_locally
  const rows = cards || stat ? lines : Math.max(lines, Math.round(height / 44)); // enough bars to fill the space
  let el = $state<HTMLElement>();

  $effect(() => {
    const me = el, box = el?.parentElement;
    if (!me || !box) return;
    const old = new Set(textsOf(box)), rest = box.offsetHeight - me.offsetHeight, from = performance.now(), key = id;
    return () => {
      tick().then(() => {
        if (!box.isConnected) return; // the page was left
        noteTall(key, Math.round(box.offsetHeight - rest));
        if (performance.now() - from > 120) settle(box, old); // a faster load never showed the bars, so its text just shows
      });
    };
  });
</script>

{#snippet bars(n: number, k: number)}
  {#if stat}<i style:width="46%" style:height="10px"></i><i class="num" style:width="58%"></i><i style:width="70%" style:height="9px"></i>
  {:else}{#each { length: n } as _, i}<i style:width="{WIDTHS[(i + k) % WIDTHS.length]}%"></i>{/each}{/if}
{/snippet}

<div class="skel-box" class:cards={cards > 0} data-skel aria-hidden="true" bind:this={el} style:min-height={height ? `${height}px` : undefined} style:--min={cards === 1 ? "100%" : `${min}px`}>
  {#if cards}
    {#each { length: cards } as _, k}<div class="card one"><div class="in">{@render bars(lines, k)}</div></div>{/each}
  {:else}<div class="in" class:fig={stat}>{@render bars(rows, 0)}</div>{/if}
</div>

<style>
  .skel-box { width: 100%; display: grid; }
  .cards { grid-template-columns: repeat(auto-fill, minmax(min(var(--min), 100%), 1fr)); gap: 14px; align-content: start; }
  .one { padding: 18px 20px; }
  /* One slow breath for each card, on opacity only, six times: about 8 seconds, and it ends at full strength. The bars come in after 80 ms, so a quick load shows none. */
  .in { display: grid; gap: 14px; align-content: space-around; padding: 4px 0; animation: skel-in 200ms var(--ease-out) 80ms backwards, skel-breathe 1.3s ease-in-out 280ms 6 alternate; }
  .in.fig { gap: 12px; padding: 4px 0 0; }
  i { display: block; height: 12px; border-radius: 999px; background: color-mix(in oklab, currentColor 13%, transparent); }
  .num { height: 32px; border-radius: 12px; }
  @keyframes skel-in { from { opacity: 0; } }
  @keyframes skel-breathe { to { opacity: 0.5; } }
</style>
