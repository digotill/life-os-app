<!-- The treat behind a to-do. It is never locked: a press opens it, ticked or not. -->
<script lang="ts">
  import { openTreat } from "./treat.svelte";
  let { treat }: { treat: string } = $props();
</script>

<button class="treat" aria-label="Open the treat: {treat}" onclick={() => openTreat(treat)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.6 7.8v5.4h10.8V7.8M1.8 5h12.4v2.8H1.8zM8 5v8.2M8 5C6.6 1.6 3.4 2.6 5 5M8 5c1.4-3.4 4.6-2.4 3 0" /></svg><span>{treat}</span></button>

<style>
  .treat { flex: none; position: relative; display: flex; align-items: center; gap: 5px; max-width: 180px; min-height: 26px; margin: 1px 0; padding: 2px 10px 2px 8px; border-radius: 999px; background: var(--gold-soft); font-size: 12px; font-weight: 600; color: var(--ink); }
  .treat::after { content: ""; position: absolute; inset: -8px 0; }
  svg { flex: none; width: 14px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linejoin: round; }
  span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  @media (max-width: 720px) { .treat { grid-row: 3; grid-column: 2; justify-self: start; } }
</style>
