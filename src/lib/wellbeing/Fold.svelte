<!-- A part of a Wellbeing page behind one line. Native details, so the keyboard and screen readers know it. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { name, hint = "", open = $bindable(false), children }: { name: string; hint?: string; open?: boolean; children: Snippet } = $props();
</script>

<details class="fold pane bare rise" bind:open>
  <summary><h2>{name}</h2><span class="hint">{hint}</span><svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg></summary>
  <div class="in">{@render children()}</div>
</details>

<style>
  .fold { border-bottom: 1px solid var(--card-line); }
  summary { display: flex; align-items: center; gap: 14px; min-height: 60px; padding: 8px 0; cursor: pointer; list-style: none; }
  summary::-webkit-details-marker { display: none; }
  h2 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; }
  .hint { flex: 1; min-width: 0; font-size: 14.5px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .chev { flex: none; width: 16px; height: 16px; fill: none; stroke: var(--ink-faint); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  .fold[open] .chev { transform: rotate(180deg); }
  .in { padding: 0 0 18px; }
  @media (hover: hover) and (pointer: fine) { summary:hover h2 { color: var(--accent); } }
  @media (max-width: 720px) {
    summary { display: grid; grid-template-columns: 1fr auto; gap: 0 12px; }
    h2 { font-size: 18px; }
    .hint { grid-row: 2; font-size: 13.5px; }
    .chev { grid-area: 1 / 2 / 3; }
  }
</style>
