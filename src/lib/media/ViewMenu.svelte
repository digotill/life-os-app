<!-- "View": what shows, the order and the size of the tiles, behind one button. No `sorts`: only the size. -->
<script lang="ts">
  import Segmented from "$lib/settings/Segmented.svelte";
  import { onBack } from "$lib/ui/back";
  import { pop } from "$lib/ui/pop";
  import type { Sort, TileSize } from "./lib-logic";

  let { kinds = [], onkind, sorts = [], sort = "new", size, onsort, onsize }: { /** what may show, any mix: its key, its name, and whether it does */ kinds?: { v: string; label: string; on: boolean }[]; onkind?: (v: string) => void; sorts?: [Sort, string][]; sort?: Sort; size: TileSize; onsort?: (s: Sort) => void; onsize: (s: TileSize) => void } = $props();
  let open = $state(false);
  let el = $state<HTMLElement>();
  $effect(() => (open ? onBack(() => (open = false)) : undefined));
</script>

<svelte:window
  onpointerdown={(e) => { if (open && !el!.contains(e.target as Node)) open = false; }}
  onkeydowncapture={(e) => { if (open && e.key === "Escape") { open = false; e.preventDefault(); e.stopPropagation(); } }}
/>

{#snippet tick()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>{/snippet}

<div class="viewer" bind:this={el}>
  <button class="btn" aria-label={sorts.length ? "Sort and size" : "Size"} aria-haspopup="dialog" aria-expanded={open} onclick={() => (open = !open)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2 5h6M12 5h2M2 11h2M8 11h6" /><circle cx="10" cy="5" r="2" /><circle cx="6" cy="11" r="2" /></svg><span>View</span></button>
  {#if open}
    <div class="pop float" role="dialog" aria-label={sorts.length ? "Sort and size" : "Size"} transition:pop>
      {#if kinds.length}
        <span class="eyebrow">What shows</span>
        <div class="sorts" role="group" aria-label="What shows">
          {#each kinds as k (k.v)}<button aria-pressed={k.on} class:on={k.on} onclick={() => onkind?.(k.v)}>{k.label}{#if k.on}{@render tick()}{/if}</button>{/each}
        </div>
      {/if}
      {#if sorts.length}
        <span class="eyebrow">Sort by</span>
        <div class="sorts" role="radiogroup" aria-label="Sort by">
          {#each sorts as [id, text] (id)}
            <button role="radio" aria-checked={id === sort} class:on={id === sort} onclick={() => onsort?.(id)}>{text}{#if id === sort}{@render tick()}{/if}</button>
          {/each}
        </div>
      {/if}
      <span class="eyebrow">Tile size</span>
      <Segmented label="Tile size" options={[{ v: "s", label: "Small" }, { v: "m", label: "Medium" }, { v: "l", label: "Large" }]} value={size} onchange={onsize} />
    </div>
  {/if}
</div>

<style>
  .viewer { position: relative; }
  circle { fill: var(--card); }
  .pop { position: absolute; top: calc(100% + 8px); right: 0; z-index: 20; display: grid; gap: 10px; width: 300px; padding: 14px; border-radius: 20px; transform-origin: 100% 0; }
  .sorts { display: grid; margin: 0 -6px 4px; }
  .sorts button { display: flex; align-items: center; justify-content: space-between; min-height: 34px; padding: 4px 10px; border-radius: 10px; font-size: 14px; font-weight: 600; color: var(--ink-soft); text-align: left; transition: color 150ms var(--ease-out); }
  .sorts button:hover { color: var(--ink); background: var(--hover); }
  .sorts .on { color: var(--ink); }
  .sorts svg { width: 14px; fill: none; stroke: var(--accent); stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  @media (max-width: 720px) {
    .viewer .btn { width: 44px; min-height: 44px; padding: 0; justify-content: center; }
    .viewer .btn span { display: none; }
    .sorts button { min-height: 44px; }
  }
</style>
