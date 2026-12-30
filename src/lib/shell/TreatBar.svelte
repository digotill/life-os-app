<!-- A to-do with a treat was ticked: the treat, one press away, or no more than its words when nothing in the app has that name. It goes by itself after 20 seconds, and stays on its to-do. -->
<script lang="ts">
  import { lift } from "$lib/ui/pop";
  import { openTreat, treat } from "$lib/treat.svelte";
  import { undo } from "$lib/undo.svelte";

  $effect(() => {
    treat.n;
    if (!treat.now) return;
    const t = setTimeout(() => (treat.now = ""), 20_000);
    return () => clearTimeout(t);
  });
</script>

{#if treat.now}
  <div class="treat float" class:up={(undo.key && undo.held !== undo.n) || undo.problem} role="status" transition:lift>
    <span class="pic"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.6 7.8v5.4h10.8V7.8M1.8 5h12.4v2.8H1.8zM8 5v8.2M8 5C6.6 1.6 3.4 2.6 5 5M8 5c1.4-3.4 4.6-2.4 3 0" /></svg></span>
    <span class="what"><small>{treat.none ? "Nothing here to open. Enjoy it:" : "Done. Your treat:"}</small><b>{treat.now}</b></span>
    {#if !treat.none}<button class="btn pri" onclick={() => openTreat(treat.now)}>Open it</button>{/if}
    <button class="x" aria-label="Close" onclick={() => (treat.now = "")}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
  </div>
{/if}

<style>
  .treat { position: fixed; left: 50%; bottom: 24px; translate: -50% 0; z-index: 60; display: flex; align-items: center; gap: 14px; width: max-content; max-width: min(520px, calc(100vw - 24px)); padding: 12px 12px 12px 16px; border-radius: 22px; }
  .up { bottom: 88px; }
  .pic { flex: none; display: grid; place-items: center; width: 44px; height: 44px; border-radius: 50%; background: var(--gold); color: var(--gold-ink); }
  .pic svg { width: 22px; }
  svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .what { flex: 1; min-width: 0; display: grid; }
  small { font-size: 13px; color: var(--ink-soft); }
  b { font-size: 18px; line-height: 1.25; overflow-wrap: anywhere; }
  .btn { flex: none; min-height: 44px; }
  .x { flex: none; display: grid; place-items: center; width: 32px; height: 32px; border-radius: 50%; color: var(--ink-soft); }
  @media (max-width: 720px) { .treat { bottom: 90px; } .up { bottom: 154px; } .x { width: 44px; height: 44px; } }
</style>
