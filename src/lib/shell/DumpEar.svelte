<!-- While the Brain dump listens (mind/dump-ear.svelte.ts), every other page says so, with the time and a way to stop it. A press on it goes to the page. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { clockOf } from "$lib/mind/dump-logic";
  import { ear, findTalk, stop } from "$lib/mind/dump-ear.svelte";
  import { lift } from "$lib/ui/pop";

  let { path }: { path: string } = $props();
  findTalk();
</script>

{#if ear.on && path !== "/plan/dump"}
  <div class="hears float" transition:lift>
    <button class="to" aria-label="Brain dump listens. Open it" onclick={() => goto("/plan/dump")}>
      <span class="dot" aria-hidden="true"><i style:transform="scale({1 + 0.9 * ear.bars[ear.bars.length - 1]})"></i></span>
      Listening <span class="time">{clockOf(ear.secs)}</span>
    </button>
    <button class="btn sm" onclick={() => stop()}>Stop</button>
  </div>
{/if}

<style>
  .hears { position: fixed; right: 24px; bottom: 24px; z-index: 60; display: flex; align-items: center; gap: 6px; min-height: 44px; padding: 5px 8px 5px 6px; border-radius: 999px; color: var(--ink); }
  .to { display: flex; align-items: center; gap: 10px; min-height: 34px; padding: 0 8px 0 10px; border-radius: 999px; font-size: 13.5px; font-weight: 550; }
  .time { min-width: 4ch; font-variant-numeric: tabular-nums; color: var(--ink-soft); }
  .dot { position: relative; width: 10px; height: 10px; border-radius: 50%; background: var(--accent); }
  .dot i { position: absolute; inset: 0; border-radius: 50%; background: var(--accent); opacity: 0.35; transition: transform 90ms linear; }
  @media (max-width: 720px) { .hears { right: 12px; bottom: calc(max(8px, env(safe-area-inset-bottom, 0px) - 10px) + 180px); } }
</style>
