<!-- A round tick with a label: one checklist line on the self-care and meals pages. -->
<script lang="ts">
  let { done, label, ontoggle }: { done: boolean; label: string; ontoggle: () => void } = $props();
</script>

<button class="row" class:done role="checkbox" aria-checked={done} onclick={ontoggle}>
  <span class="tick"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg></span>
  <span class="text">{label}</span>
</button>

<style>
  .row { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 40px; padding: 4px 0; text-align: left; }
  .tick {
    flex: none; width: 24px; height: 24px; border-radius: 50%; display: grid; place-items: center;
    border: 1.5px solid var(--ink-faint); color: transparent;
    transition: background-color 150ms var(--ease-out), border-color 150ms var(--ease-out), transform 120ms var(--ease-out);
  }
  .row:active .tick { transform: scale(0.9); }
  .tick svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .done .tick { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); }
  .text { flex: 1; min-width: 0; overflow-wrap: anywhere; transition: color 150ms var(--ease-out); }
  .done .text { color: var(--ink-faint); text-decoration: line-through; }
  @media (max-width: 720px) { .row { min-height: 44px; } }
</style>
