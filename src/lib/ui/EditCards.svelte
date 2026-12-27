<!-- The button that opens the cards of a page for a change, and says Done. Each group of cards on the page is a Cards.svelte. -->
<script lang="ts">
  import { closes } from "$lib/shell/first.svelte";
  import { here, leaves } from "$lib/shell/keep.svelte";
  import { edits } from "./edits.svelte";

  let { page }: { page: string } = $props();
  const on = $derived(edits.page === page), me = here();
  const end = () => { if (edits.page === page) edits.page = ""; };
  closes(() => on, end);
  leaves(end);
  $effect(() => end);
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape" || !on || e.defaultPrevented || me?.quiet) return;
    e.preventDefault();
    end();
  }
</script>

<svelte:window onkeydown={key} />
<button class="edit" class:on aria-pressed={on} data-tell="Take cards out, bring them back, or move them." onclick={() => (edits.page = on ? "" : page)}>{on ? "Done" : "Edit"}</button>

<style>
  .edit { min-height: 30px; padding: 3px 14px; border-radius: 999px; font-size: 13.5px; font-weight: 700; color: var(--ink-soft); background: var(--hover); transition: transform 120ms var(--ease-out), background-color 150ms var(--ease-out), color 150ms var(--ease-out); }
  .edit.on { background: var(--accent); color: var(--accent-ink); }
  .edit:active { transform: scale(0.96); }
  @media (hover: hover) and (pointer: fine) { .edit:not(.on):hover { color: var(--ink); background: var(--soft); } }
  @media (max-width: 720px) { .edit { min-height: 44px; } }
</style>
