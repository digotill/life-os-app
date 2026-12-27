<!-- A heat strip: one cell per value (0 to 1), the more the stronger. Cells fade in left to right; `titles` give each one a tooltip. Many cells stand closer, so they stay in the card. -->
<script lang="ts">
  import { tip } from "./tip";
  let { values, titles = [], label = "", today = -1 }: { values: number[]; titles?: string[]; label?: string; today?: number } = $props();
</script>

<div class="strip" style:gap="{values.length > 60 ? 0 : values.length > 30 ? 1 : 3}px" role="img" aria-label={label || "Activity"}>
  {#each values as v, i}<span class:today={i === today} style:--v={Math.max(0, Math.min(1, v))} style:--d="{Math.min(i, 30) * 14}ms" use:tip={titles[i] ?? ""}></span>{/each}
</div>

<style>
  .strip { display: flex; }
  span { flex: 1; min-width: 0; max-width: 18px; height: 22px; border-radius: 999px; background: color-mix(in srgb, var(--viz, var(--accent)) calc(var(--v) * 100%), var(--viz-track, var(--hover))); animation: pop 360ms var(--ease-out) var(--d) backwards; transition: transform 120ms var(--ease-out); }
  span.today { outline: 1.5px solid var(--ink-faint); outline-offset: 1px; }
  @media (hover: hover) and (pointer: fine) { span:hover { transform: scaleY(1.18); } }
  :global(html[data-nav]) span { animation: none; }
  @keyframes pop { from { opacity: 0; transform: scale(0.6); } }
</style>
