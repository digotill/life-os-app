<!-- A folded group of apps: its name, how many, and one plain sentence about them, which also shows while it is shut.
     Its rows are built when it is opened, and then a few at a time: `children` gets how many to show now. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { FIRST, STEP, grow } from "./grow";

  let { title, count, line, open = false, children }: { title: string; count: number; line?: string; open?: boolean; children: Snippet<[number]> } = $props();
  // Its own state: `{open}` alone is set again with each new number, and shuts a group that was opened by hand.
  let shown = $state(false);
  $effect.pre(() => { shown = open; });
  let seen = $state(false);
  let built = $state(FIRST);
  $effect.pre(() => { if (shown) seen = true; });
</script>

<details bind:open={shown}>
  <summary onclick={() => (seen = true)}>
    <span class="text"><span class="title">{title} <b>{count}</b></span>{#if line}<span class="line">{line}</span>{/if}</span>
    <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
  </summary>
  {#if seen}<div class="in">{@render children(built)}{#if built < count}<span class="next" use:grow={() => (built += STEP)}></span>{/if}</div>{/if}
</details>

<style>
  details, .in { position: relative; }
  /* The rules start 18 px in, as between rows. */
  details + :global(details)::before, .in::before { content: ""; position: absolute; z-index: 1; top: 0; left: var(--in, 18px); right: 0; height: 1px; background: var(--card-line); }
  summary { display: flex; align-items: center; gap: 14px; min-height: 62px; padding: 12px var(--in, 18px); cursor: pointer; list-style: none; }
  summary::-webkit-details-marker { display: none; }
  .text { flex: 1; min-width: 0; display: grid; gap: 1px; }
  .title { font-size: 15px; font-weight: 700; }
  .title b { margin-left: 4px; font-weight: 600; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .line { font-size: 13px; line-height: 1.4; color: var(--ink-soft); }
  svg { flex: none; width: 14px; height: 14px; fill: none; stroke: var(--ink-faint); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  details[open] > summary svg { transform: rotate(180deg); }
  @media (hover: hover) and (pointer: fine) { summary:hover .title { color: var(--accent); } }
  .next { display: block; height: 1px; }
  @media (max-width: 720px) { summary { padding-inline: var(--in, 14px); } details + :global(details)::before, .in::before { left: var(--in, 14px); } }
</style>
