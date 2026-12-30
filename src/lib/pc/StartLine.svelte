<!-- What starts with Windows, as switches: in the menu of an app and in the list of what starts. What nobody can change does not show. -->
<script lang="ts">
  import Switch from "$lib/settings/Switch.svelte";
  import { keep, type Row } from "./startup-logic";
  import type { Starts } from "./starts.svelte";

  let { name, entries, starts, bin = false }: { /** the app's name */ name: string; entries: Row[]; starts: Starts; /** with a button that takes the entry out */ bin?: boolean } = $props();
  let pressed = $state.raw<string[]>([]); // a switch he pressed stays under his hand, also that of a program that is gone
</script>

{#each entries as e (e.key)}
  <div class="line" class:alone={bin && entries.length === 1}>
    <span class="word">{bin && entries.length > 1 && e.name === name ? "The app" : bin ? e.name : e.name === name ? "Starts with Windows" : `${e.name} starts with Windows`}{#if e.gone}<i>Its program is gone</i>{:else if starts.waits.includes(e.key)}<i role="status">Waiting for Windows…</i>{:else if bin && keep(e)}<i>Better on</i>{/if}</span>
    {#if (bin || e.gone) && e.out}<button class="out" aria-label="Delete {e.name}" onclick={() => starts.takeOut(e)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4.5 7h15M9.5 7V4.8h5V7M6.5 7l.8 12.2h9.4L17.5 7M10.2 10.5v5.5M13.8 10.5v5.5" /></svg></button>{/if}
    {#if !e.gone || e.on || pressed.includes(e.key)}<Switch small on={e.on} label="{e.name} starts with Windows" onchange={(on) => { pressed = [...pressed, e.key]; starts.flip(e, on); }} />{/if}
  </div>
  {#if starts.bad?.key === e.key}<span class="bad" role="alert">{starts.bad.text}</span>{/if}
{/each}

<style>
  .line { display: flex; align-items: center; gap: 12px; min-height: 36px; font-size: 14px; line-height: 1.35; }
  .alone .word { font-size: 15px; font-weight: 650; }
  .alone i { font-weight: 400; }
  .word { flex: 1; min-width: 0; overflow-wrap: anywhere; color: var(--ink); }
  i { display: block; font-style: normal; font-size: 13px; color: var(--ink-soft); }
  .out { display: grid; place-items: center; width: 36px; height: 36px; border-radius: 50%; color: var(--ink-faint); }
  .out svg { width: 20px; height: 20px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .out:active { transform: scale(0.94); }
  @media (hover: hover) and (pointer: fine) { .out:hover { background: var(--hover); color: var(--bad); } }
  .bad { display: block; font-size: 13px; line-height: 1.35; color: var(--bad); }
  @media (max-width: 720px) { .line { min-height: 44px; } .out { width: 44px; height: 44px; } }
</style>
