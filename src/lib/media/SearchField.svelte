<!-- The search field in the head of Photos, Screenshots and Clips. `combo` names a list to pick from (ui/Combo.svelte). -->
<script lang="ts">
  let { q = $bindable(""), hint, label, combo, onenter }: { q?: string; hint: string; label: string; combo?: string; onenter?: () => void } = $props();
  function key(e: KeyboardEvent) {
    if (e.key === "Enter" && q.trim() && onenter) onenter();
    else if (e.key === "Escape" && q) q = "";
    else return;
    e.preventDefault();
  }
</script>

<label class="find pane">
  <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="7" cy="7" r="4.5" /><path d="M10.5 10.5L14 14" /></svg>
  <input type="search" bind:value={q} data-combo={combo} placeholder={hint} aria-label={label} autocomplete="off" spellcheck="false" onkeydown={key} />
</label>

<style>
  .find { display: flex; align-items: center; gap: 8px; flex: 0 1 290px; min-width: 0; min-height: 40px; padding: 0 16px; border-radius: 999px; background: var(--glass); border: 1px solid var(--card-line); }
  svg { flex: none; width: 15px; fill: none; stroke: var(--ink-soft); stroke-width: 1.8; stroke-linecap: round; }
  input { flex: 1; width: 100%; min-width: 0; padding: 0; border: 0; background: none; font: inherit; font-size: 14.5px; color: var(--ink); }
  .find:focus-within { outline: 2px solid var(--accent); outline-offset: 2px; }
  input:focus-visible { outline: none; }
  @media (max-width: 720px) { .find { flex: 1 1 160px; min-height: 44px; gap: 6px; padding: 0 12px; } }
</style>
