<!-- The Undo bar: 10 seconds after a delete, at the bottom. Ctrl + Z works too, outside a text box. -->
<script lang="ts">
  import { lift } from "$lib/ui/pop";
  import { prefs } from "$lib/prefs.svelte";
  import { rateOf } from "$lib/prefs-logic";
  import { undo, takeBack, dismiss } from "$lib/undo.svelte";
  import { morning } from "$lib/overview/morning-state.svelte";

  const WAIT = 10_000;
  const line = $derived(WAIT * rateOf(prefs.speed)); // Animation speed plays the line slower: at this length it still ends with the wait
  $effect(() => {
    if (!undo.key) return;
    undo.n; // a new delete starts the wait again
    const t = setTimeout(dismiss, WAIT);
    return () => clearTimeout(t);
  });
  $effect(() => {
    if (!undo.problem || undo.key) return; // its time starts when it shows
    const t = setTimeout(() => (undo.problem = ""), 6000);
    return () => clearTimeout(t);
  });
  function key(e: KeyboardEvent) {
    if (!undo.key || !(e.ctrlKey || e.metaKey) || e.key.toLowerCase() !== "z" || e.shiftKey) return;
    const el = document.activeElement as HTMLElement | null;
    if (el && (el.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(el.tagName))) return;
    e.preventDefault();
    takeBack();
  }
  const short = (s: string) => (s.length > 36 ? s.slice(0, 35).trimEnd() + "…" : s);
</script>

<svelte:window onkeydown={key} />

{#if undo.key}
  <!-- A second delete keeps the bar and only starts its line again: two bars over each other could not be read. -->
  <div class="undo float" class:low={morning.open} role="status" transition:lift>
    <span class="what">{undo.verb} “{short(undo.what)}”</span>
    <button class="btn sm pri" onclick={takeBack}>Undo</button>
    <button class="x" aria-label="Close" onclick={dismiss}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg>
    </button>
    {#key undo.n}<i class="time" style="--wait: {line}ms" aria-hidden="true"></i>{/key}
  </div>
{:else if undo.problem}
  <div class="undo float" class:low={morning.open} role="alert" transition:lift><span class="what">{undo.problem}</span></div>
{/if}

<style>
  .undo {
    position: fixed; left: 50%; bottom: 24px; translate: -50% 0; z-index: 60;
    display: flex; align-items: center; gap: 10px; overflow: hidden;
    min-height: 44px; width: max-content; max-width: min(560px, calc(100vw - 32px)); padding: 6px 8px 6px 16px; border-radius: 999px;
    color: var(--ink);
  }
  :global(body:has(.jarvis:not(.start))) .undo { bottom: 112px; } /* above the message box of an open chat */
  .what { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13.5px; font-weight: 550; }
  [role="alert"] .what { white-space: normal; } /* what is wrong is never cut off */
  .x { display: grid; place-items: center; width: 28px; height: 28px; border-radius: 50%; color: var(--ink-faint); }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: var(--soft); color: var(--ink); } }
  .x svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .time { position: absolute; left: 0; bottom: 0; height: 2px; width: 100%; background: var(--accent); opacity: 0.5; transform-origin: left; animation: go var(--wait) linear forwards; }
  @keyframes go { to { transform: scaleX(0); } }
  /* Phone size: above the bar at the bottom. */
  @media (max-width: 720px) {
    .undo { bottom: calc(max(8px, env(safe-area-inset-bottom, 0px) - 10px) + 126px); }
    .undo.low { bottom: calc(max(8px, env(safe-area-inset-bottom, 0px)) + 8px); } /* the morning page has no bar there */
    .x { width: 44px; height: 44px; }
  }
</style>
