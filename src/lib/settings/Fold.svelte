<!-- Rows that are seldom needed, behind one line. Native details, so the keyboard and screen readers know it. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { label, hint = "", flag = "", children }: { label: string; hint?: string; flag?: string; children: Snippet } = $props();
</script>

<details class="fold">
  <summary>
    <span class="label">{label}</span>
    {#if flag}<span class="flag">{flag}</span>{/if}
    <span class="hint">{hint}</span>
    <svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
  </summary>
  <div class="in">{@render children()}</div>
</details>

<style>
  summary, .in { position: relative; }
  summary { display: flex; align-items: center; gap: 10px; min-height: 52px; padding: 10px var(--in, 18px); isolation: isolate; cursor: pointer; list-style: none; }
  /* The rules start 18 px in, as between rows. */
  summary::before, .in::before { content: ""; position: absolute; top: 0; left: 18px; right: 0; height: 1px; background: var(--card-line); }
  /* What lights up under the mouse: round, and wider than the words, which stand in line with the other rows. */
  summary::after { content: ""; position: absolute; z-index: -1; inset: 4px calc(var(--in, 18px) - 12px); border-radius: 12px; }
  summary::-webkit-details-marker { display: none; }
  .fold:first-child > summary::before { display: none; }
  .label { font-size: 14.5px; font-weight: 600; }
  .flag { font-size: 12px; font-weight: 600; color: var(--warn); }
  .hint { margin-left: auto; font-size: 13px; color: var(--ink-faint); text-align: right; }
  .chev { flex: none; width: 14px; height: 14px; fill: none; stroke: var(--ink-faint); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  .fold[open] > summary .chev { transform: rotate(180deg); }
  @media (hover: hover) and (pointer: fine) { summary:hover::after { background: var(--hover); } }
  @media (max-width: 720px) { /* the hint goes under the label, as in a row */
    summary { display: grid; grid-template-columns: 1fr auto auto; gap: 0 10px; min-height: 56px; --in: 14px; }
    .hint { grid-row: 2; grid-column: 1; margin: 0; text-align: left; }
    .hint:empty { display: none; }
    .chev { grid-row: 1 / 3; grid-column: 3; }
    summary::before, .in::before { left: 14px; }
  }
</style>
