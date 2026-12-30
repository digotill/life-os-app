<!-- What a game costs: how much less it is, the price, and the old one crossed out. -->
<script lang="ts">
  import { cost } from "./logic";
  import type { Game } from "./api";
  let { g, short = false }: { g: Game; /** without the old price */ short?: boolean } = $props();
  const now = $derived(cost(g));
</script>

{#if now}<span class="price">{#if g.off && !g.why.startsWith("free ")}<b>{short ? `-${g.off}%` : `${g.off}% off`}</b>{/if}<span>{now}</span>{#if g.was && !short}<s>{g.was}</s>{/if}</span>{/if}

<style>
  .price { display: inline-flex; align-items: baseline; gap: 8px; white-space: nowrap; font-weight: 700; color: var(--ink); font-variant-numeric: tabular-nums; }
  b { padding: 0 8px; border-radius: 99px; background: var(--accent); color: var(--accent-ink); font-weight: 700; text-shadow: none; }
  s { font-weight: 400; color: var(--ink-soft); }
</style>
