<!-- A plain bar chart: one bar per value, the first and last bars labelled. `says` stands over its bar. -->
<script lang="ts">
  import { tip } from "$lib/viz/tip";
  import { morph } from "$lib/viz/morph.svelte";
  type Bar = { value: number; label: string; title: string; hi?: boolean; says?: string };
  let { bars, height = 110, id = "" }: { bars: Bar[]; height?: number; id?: string } = $props();
  const max = $derived(Math.max(1, ...bars.map((b) => b.value)));
  // svelte-ignore state_referenced_locally
  const shape = morph(() => bars.map((b) => Math.max(0.04, b.value / max)), id || "gym:" + bars.map((b) => b.label).join());
</script>

<div class="chart" style:min-height="{height}px" role="img" aria-label={bars.map((b) => b.title).join("; ")}>
  {#each bars as b, i}
    <span class="slot" use:tip={b.title}>{#if b.says}<b class="says" style:bottom="{Math.max(4, (b.value / max) * 100)}%">{b.says}</b>{/if}<span class="cut"><span class="bar" class:hi={b.hi} class:zero={!b.value}
      style:transform="translateY({(1 - (shape.current[i] ?? 0)) * 100}%)"></span></span>
      {#if i === 0 || i === bars.length - 1}<span class="label" class:end={i > 0}>{b.label}</span>{/if}</span>
  {/each}
</div>

<style>
  .chart { flex: 1; display: flex; align-items: flex-end; gap: 8px; margin-bottom: 26px; }
  .slot { flex: 1; min-width: 4px; max-width: 96px; align-self: stretch; display: flex; align-items: flex-end; position: relative; }
  .cut { width: 100%; height: 100%; overflow: hidden; }
  .bar { display: block; width: 100%; height: 100%; border-radius: 6px 6px 3px 3px; background: var(--accent); opacity: 0.75; }
  .bar.hi { opacity: 1; }
  .bar.zero { opacity: 0.18; }
  @media (hover: hover) and (pointer: fine) { .slot:hover .bar { opacity: 1; } }
  .bar { transition: opacity 120ms var(--ease-out); }
  .says { position: absolute; left: 50%; translate: -50% 0; padding-bottom: 5px; font-size: 16px; white-space: nowrap; }
  .slot:last-child .says { left: auto; right: 0; translate: none; }
  .slot:first-child .says { left: 0; translate: none; }
  .chart:has(.says) { margin-top: 30px; }
  .label { position: absolute; top: calc(100% + 8px); left: 0; font-size: 12px; color: var(--ink-faint); white-space: nowrap; }
  .label.end { left: auto; right: 0; }
</style>
