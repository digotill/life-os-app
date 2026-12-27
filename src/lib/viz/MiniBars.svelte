<!-- A few bars, one per value; they move from old values to new ones ($lib/viz/morph). `mark` lights one bar, `labels` sit under them; a tooltip names the bar by `tips`, else by its label.
     With `onpick` there is no tooltip: each bar is a button named by `tips`, and the page shows the one picked. -->
<script lang="ts">
  import { tip } from "./tip";
  import { morph } from "./morph.svelte";
  let { values, labels = [], tips = [], mark = -1, height = 56, label = "", wide = 28, onpick }: { values: number[]; labels?: string[]; tips?: string[]; mark?: number; height?: number; label?: string; wide?: number; onpick?: (i: number) => void } = $props();
  const max = $derived(Math.max(1, ...values));
  // svelte-ignore state_referenced_locally
  const shape = morph(() => values.map((v) => Math.max((v ? 6 : 3) / height, v / max)), "mini:" + (label || labels.join()));
</script>

<div class="bars" style:height="{height}px" style:--mw="{wide}px" role={onpick ? "group" : "img"} aria-label={label || "Bars"}>
  {#each values as v, i}
    <svelte:element this={onpick ? "button" : "span"} class="col" type={onpick ? "button" : undefined} role={onpick ? "button" : undefined} aria-label={onpick ? tips[i] : undefined} aria-pressed={onpick ? i === mark : undefined}
      onpointerenter={() => onpick?.(i)} onfocus={() => onpick?.(i)} onclick={() => onpick?.(i)} use:tip={onpick ? "" : tips[i] ? `${tips[i]}: ${v}` : labels[i] ? `${labels[i]}: ${v}` : String(v)}>
      <span class="cut"><span class="bar" class:hi={i === mark} class:zero={!v} style:transform="translateY({(1 - (shape.current[i] ?? 0)) * 100}%)"></span></span>
      {#if labels[i]}<span class="lab">{labels[i]}</span>{/if}
    </svelte:element>
  {/each}
</div>

<style>
  .bars { display: flex; align-items: flex-end; gap: 5px; margin-bottom: 18px; }
  .col { position: relative; flex: 1; min-width: 6px; max-width: var(--mw, 28px); height: 100%; display: flex; align-items: flex-end; padding: 0; }
  .cut { width: 100%; height: 100%; overflow: hidden; }
  .bar { display: block; width: 100%; height: 100%; border-radius: 5px 5px 2px 2px; background: var(--viz, var(--accent)); opacity: 0.55; transition: opacity 120ms var(--ease-out); }
  .bar.hi { opacity: 1; }
  .bar.zero { opacity: 0.18; }
  @media (hover: hover) and (pointer: fine) { .col:hover .bar { opacity: 1; } }
  .lab { position: absolute; top: calc(100% + 4px); left: 50%; translate: -50% 0; font-size: 11px; color: var(--ink-faint); white-space: nowrap; }
</style>
