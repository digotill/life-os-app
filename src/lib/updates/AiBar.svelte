<!-- How much of the graphics card a model takes: "12.4 of 16 GB, should fit". -->
<script lang="ts">
  import { fit } from "./logic";
  import type { AiStory } from "./types";
  let { a }: { a: AiStory } = $props();
  const f = $derived(fit(a));
</script>

{#if f}
  <span class="fit" class:ok={f.ok}>
    {#if f.share !== undefined}<span class="bar"><i style:transform="scaleX({f.share})"></i></span>{/if}
    <span class="text">{f.text}</span>
  </span>
{/if}

<style>
  .fit { display: grid; gap: 6px; font-size: 13.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .bar { display: block; height: 7px; border-radius: 999px; background: color-mix(in oklab, var(--ink) 13%, transparent); overflow: hidden; }
  i { display: block; height: 100%; border-radius: 999px; background: var(--ink-soft); transform-origin: left; }
  @media (prefers-reduced-motion: reduce) { i { animation: none; } }
  .ok i { background: var(--updates); }
  .text { text-wrap: balance; }
  .ok .text { color: var(--ink); font-weight: 600; }
</style>
