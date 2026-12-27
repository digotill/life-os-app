<!-- A progress ring with the figure in its middle (children). Fills from 0 as the window opens, eases to new values. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { tip } from "./tip";
  let { value, size = 72, width = 8, title = "", children }: { value: number; size?: number; width?: number; title?: string; children?: Snippet } = $props();
  const r = $derived((size - width) / 2);
  const c = $derived(2 * Math.PI * r);
  const off = $derived(c * (1 - Math.max(0, Math.min(1, value || 0))));
</script>

<span class="ring" use:tip={title} style:width="{size}px" style:height="{size}px">
  <svg viewBox="0 0 {size} {size}" aria-hidden="true" style:--c={c}>
    <circle class="track" cx={size / 2} cy={size / 2} {r} stroke-width={width} />
    <circle class="fill" cx={size / 2} cy={size / 2} {r} stroke-width={width} stroke-dasharray={c} stroke-dashoffset={off} transform="rotate(-90 {size / 2} {size / 2})" />
  </svg>
  {#if children}<span class="mid">{@render children()}</span>{/if}
</span>

<style>
  .ring { position: relative; display: inline-grid; place-items: center; flex: none; }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  circle { fill: none; }
  .track { stroke: var(--viz-track, var(--hover)); }
  .fill { stroke: var(--viz, var(--accent)); stroke-linecap: round; transition: stroke-dashoffset 600ms var(--ease-out); animation: ring 900ms var(--ease) 80ms backwards; }
  :global(html[data-nav]) .fill { animation: none; }
  @keyframes ring { from { stroke-dashoffset: var(--c); } }
  .mid { position: relative; font-size: 13px; font-weight: 700; font-variant-numeric: tabular-nums; }
</style>
