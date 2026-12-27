<!-- A thin progress bar. It eases to new values; the tooltip gives the exact figures. -->
<script lang="ts">
  import { tip } from "./tip";
  let { value, label = "", height = 6 }: { value: number; label?: string; height?: number } = $props();
  const v = $derived(Math.max(0, Math.min(1, value || 0)));
</script>

<span class="meter" style:height="{height}px" role="img" aria-label={label || `${Math.round(v * 100)}%`} use:tip={label || `${Math.round(v * 100)}%`}>
  <span class="fill" style:transform="scaleX({v})"></span>
</span>

<style>
  .meter { display: block; position: relative; border-radius: 999px; background: var(--viz-track, var(--hover)); overflow: hidden; min-width: 24px; }
  .fill { position: absolute; inset: 0; border-radius: 999px; background: var(--viz, var(--accent)); transform-origin: left; transition: transform 600ms var(--ease-out); }
</style>
