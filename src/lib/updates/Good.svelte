<!-- Good to know: at most four small lines in one small card. -->
<script lang="ts">
  import Spark from "$lib/viz/Spark.svelte";
  import { canMake, openDriver, openLink } from "./updates.svelte";
  import { GOOD } from "./icons";
  import type { Line } from "./types";
  let { lines }: { lines: Line[] } = $props();
  const press = (l: Line) => (l.kind === "driver" ? (canMake() ? openDriver : undefined) : l.url ? () => openLink(l.url!) : undefined);
</script>

{#snippet inside(l: Line)}
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d={GOOD[l.kind] ?? GOOD.app} /></svg>
  <span class="say">{l.line}</span>
  {#if (l.points?.length ?? 0) > 1}<span class="spark"><Spark values={l.points!} width={104} height={30} /></span>{/if}
  {#if press(l)}<svg class="to" viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6" /></svg>{/if}
{/snippet}

<ul class="card">
  {#each lines as l (l.id)}
    {@const go = press(l)}
    <li>{#if go}<button onclick={go}>{@render inside(l)}</button>{:else}<div>{@render inside(l)}</div>{/if}</li>
  {/each}
</ul>

<style>
  ul { margin: 0; padding: 6px; list-style: none; }
  li > * { display: flex; align-items: center; gap: 14px; width: 100%; min-height: 48px; padding: 9px 14px; text-align: left; border-radius: calc(var(--radius) - 6px); }
  svg { flex: none; width: 21px; height: 21px; fill: none; stroke: var(--updates); stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .to { width: 16px; height: 16px; stroke: var(--ink-soft); }
  .say { flex: 1; min-width: 0; font-size: 15.5px; line-height: 1.4; overflow-wrap: anywhere; }
  .spark { --accent: var(--updates); flex: none; }
  .spark :global(svg) { stroke: none; }
  @media (hover: hover) and (pointer: fine) { button:hover { background: var(--soft); } }
  @media (max-width: 720px) { li > * { padding: 9px 10px; gap: 12px; } .say { font-size: 15px; } .spark :global(svg) { width: 72px !important; } }
</style>
