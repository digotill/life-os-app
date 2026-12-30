<!-- One of the drawings a section can have (icons.ts), by its word. -->
<script lang="ts">
  import { ICONS } from "./icons";
  let { name }: { name: string } = $props();
  const a = $derived(ICONS[name] ?? ICONS.box);
</script>

<svg viewBox="0 0 24 24" aria-hidden="true">{#each [a.d, a.m] as d, i (i)}{#if d}<path {d} />{/if}{/each}{#if a.c}<path class="c" d={a.c} />{/if}{#if a.l}<path class="l" d={a.l} />{/if}</svg>

<style>
  svg { width: var(--ic, 20px); height: var(--ic, 20px); overflow: visible; }
  path { fill: none; stroke: currentColor; stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  .c { fill: var(--area-own); stroke: var(--area-own); stroke-width: 1; }
  .l { stroke: var(--area-own); }
</style>
