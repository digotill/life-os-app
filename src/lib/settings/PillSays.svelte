<!-- PC > Settings: the pill at the bottom of the screen, on or off, and what it shows (`pill_says` in settings.json, a word for each kind). -->
<script lang="ts">
  import Row from "./Row.svelte";
  import Switch from "./Switch.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { GROUPS, flip, shows } from "./pill-logic";

  let { onerror }: { onerror: (e: unknown) => void } = $props();
  const on = $derived(GROUPS.some((g) => shows(prefs.says, g)));
  const set = (says: Record<string, boolean>) => setPref("says", says).catch(onerror);
</script>

<Row label="Show the pill"><Switch label="Show the pill" {on} onchange={(v) => set(v ? {} : Object.fromEntries(GROUPS.flatMap((g) => g.kinds).map((k) => [k, false])))} /></Row>
<div class="chips" role="group" aria-label="What the pill shows">
  {#each GROUPS as g (g.label)}
    <button class="chip" aria-pressed={shows(prefs.says, g)} onclick={() => set(flip(prefs.says, g))}>{g.label}</button>
  {/each}
</div>

<style>
  .chips { display: flex; flex-wrap: wrap; gap: 8px; padding: 4px 0 10px; }
  .chip { min-height: 34px; padding: 0 14px; border-radius: 999px; background: var(--hover); font-size: 14px; font-weight: 600; color: var(--ink-soft); transition: transform 140ms var(--ease-out), background-color 150ms var(--ease-out), color 150ms var(--ease-out); }
  .chip[aria-pressed="true"] { background: var(--accent); color: var(--accent-ink); }
  .chip:active { transform: scale(0.96); }
  @media (max-width: 720px) { .chip { min-height: 44px; } }
</style>
