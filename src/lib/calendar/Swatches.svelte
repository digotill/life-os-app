<!-- A calendar's dot. A click opens a few colours to pick from; the pick stays in Life OS (settings.json). -->
<script lang="ts">
  import { pop } from "$lib/ui/pop";
  import { room } from "$lib/ui/room";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { SWATCHES } from "./colors";

  let { c, name = false, up = false }: { c: { id: string; name: string; color: string }; name?: boolean; up?: boolean } = $props();

  let open = $state(false);
  let failed = $state(false);
  let root = $state<HTMLElement>();

  async function pick(hex: string | null) {
    const next = { ...prefs.calColors };
    if (hex) next[c.id] = hex;
    else delete next[c.id];
    try {
      await setPref("calColors", next);
      open = failed = false;
    } catch {
      failed = true;
    }
  }
  // The calendar's keys (arrows, D, W, M) must not fire from inside the colours.
  function keys(e: KeyboardEvent) {
    if (!open) return;
    e.stopPropagation();
    if (e.key === "Escape") open = false;
  }
</script>

<svelte:window onpointerdown={(e) => open && !root?.contains(e.target as Node) && (open = false)} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span class="sw" bind:this={root} onkeydown={keys}>
  <button type="button" class="dot" aria-label="Colour of {c.name}" aria-expanded={open} onclick={() => (open = !open)}>
    <i style:--cal={c.color}></i>{#if name}{c.name}{/if}
  </button>
  {#if open}
    <span class="pick float" class:up role="group" aria-label="Colours for {c.name}" use:room transition:pop>
      {#each SWATCHES as [hex, label] (hex)}
        <button type="button" class="s" style:--cal={hex} aria-label={label} aria-pressed={c.color === hex} onclick={() => pick(hex)}></button>
      {/each}
      {#if prefs.calColors[c.id]}<button type="button" class="reset" onclick={() => pick(null)}>Use the first colour</button>{/if}
      {#if failed}<span class="bad" role="alert">Not saved.</span>{/if}
    </span>
  {/if}
</span>

<style>
  .sw { position: relative; display: inline-flex; }
  button { transition: transform 160ms var(--ease-out), background-color 150ms var(--ease-out); }
  button:active { transform: scale(0.95); }
  .dot { display: inline-flex; align-items: center; justify-content: center; gap: 6px; min-width: 24px; min-height: 24px; padding: 0 4px; border-radius: 999px; }
  @media (hover: hover) and (pointer: fine) { .dot:hover, .reset:hover { background: var(--hover); color: var(--ink); } }
  i { width: 10px; height: 10px; border-radius: 50%; background: var(--cal); }
  .pick {
    position: absolute; left: 0; top: calc(100% + 6px); z-index: 20;
    display: grid; grid-template-columns: repeat(5, 26px); gap: 6px; padding: 10px;
    border-radius: 14px;
    transform-origin: top left;
  }
  .pick.up { top: auto; bottom: calc(100% + 6px); transform-origin: bottom left; } /* the settings card clips what hangs below it */
  .s { width: 26px; height: 26px; border-radius: 50%; background: var(--cal); }
  .s[aria-pressed="true"] { box-shadow: inset 0 0 0 2px var(--card), 0 0 0 2px var(--ink); }
  .reset, .bad { grid-column: 1 / -1; min-height: 26px; border-radius: 999px; font-size: 12px; color: var(--ink-soft); }
  .bad { color: var(--accent); text-align: center; }
  /* Phone size: 44 px to press around the same small circles. */
  @media (max-width: 720px) {
    .dot { position: relative; }
    .dot::after { content: ""; position: absolute; inset: -10px min(0px, (100% - 44px) / 2); }
    .pick { grid-template-columns: repeat(5, 30px); gap: 14px; padding: 16px; }
    .s { position: relative; width: 30px; height: 30px; }
    .s::after { content: ""; position: absolute; inset: -7px; }
    .reset { min-height: 44px; font-size: 14px; }
  }
</style>
