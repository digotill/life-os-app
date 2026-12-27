<!-- A labelled bar chart: a column per value with its label under it, a tooltip with the exact value, a faint mid line. Bars grow on first view and move from old values to new ones ($lib/viz/morph). -->
<script lang="ts">
  import { tip } from "./tip";
  import { morph } from "./morph.svelte";
  type Col = { value: number; label: string; tip: string; hi?: boolean };
  let { cols, height = 120, id = "" }: { cols: Col[]; height?: number; id?: string } = $props();
  const max = $derived(Math.max(1, ...cols.map((c) => c.value)));
  // svelte-ignore state_referenced_locally
  const shape = morph(() => cols.map((c) => Math.max((c.value ? 6 : 3) / height, c.value / max)), id || "cols:" + cols.map((c) => c.label).join());
</script>

<div class="cols" class:many={cols.length > 20} style:height="{height}px" role="img" aria-label={cols.map((c) => c.tip).join("; ")}>
  <i class="mid"></i>
  {#each cols as c, i}
    <span class="col" use:tip={c.tip}>
      <span class="cut"><span class="bar" class:hi={c.hi} class:zero={!c.value} style:transform="translateY({(1 - (shape.current[i] ?? 0)) * 100}%)"></span></span>
      <span class="lab" class:hi={c.hi}>{c.label}</span>
    </span>
  {/each}
</div>

<style>
  .cols { position: relative; display: flex; align-items: flex-end; gap: 6px; margin-bottom: 22px; justify-content: space-between; }
  .many { gap: clamp(2px, 1%, 6px); } /* a month of days fits a narrow card too */
  .many .col { min-width: 2px; }
  .mid { position: absolute; left: 0; right: 0; top: 50%; border-top: 1px dashed var(--card-line); pointer-events: none; }
  .col { position: relative; flex: 1; min-width: 6px; max-width: 72px; height: 100%; display: flex; align-items: flex-end; border-radius: 8px; transition: background-color 150ms var(--ease-out); }
  @media (hover: hover) and (pointer: fine) { .col:hover { background: var(--hover); } .col:hover .bar { opacity: 1; } }
  .cut { width: 100%; height: 100%; overflow: hidden; }
  .bar { display: block; width: 100%; height: 100%; border-radius: 6px 6px 2px 2px; background: var(--accent); opacity: 0.6; transition: opacity 150ms var(--ease-out); }
  .bar.hi { opacity: 1; }
  .bar.zero { opacity: 0.2; }
  .lab { position: absolute; top: calc(100% + 5px); left: 50%; translate: -50% 0; font-size: 12px; color: var(--ink-faint); white-space: nowrap; }
  .lab.hi { color: var(--ink); font-weight: 600; }
</style>
