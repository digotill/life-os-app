<!-- One part of Settings: a plain card with its name, what is in it, and the rows behind a press. The head of an open one is lighter.
     Native details, as Fold. `tell` is for the tutorial. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import { stood } from "$lib/ui/fold";

  let { id, icon, title, line, flag = "", tell, open = $bindable(), children }: {
    id: string; icon: string; title: string; /** what is in it, in a few words */ line: string; /** something in it needs a look */ flag?: string; tell: string; open?: boolean; children: Snippet;
  } = $props();
  // A colour still on its way in a part that shuts would never end, and the window would draw frames for ever.
  const rest = async (e: Event) => { const d = e.currentTarget as HTMLDetailsElement; await stood(); if (!d.open) for (const a of d.querySelector(".in")!.getAnimations({ subtree: true })) a.cancel(); };
</script>

<details class="part card" id="s-{id}" data-stays data-tell={tell} bind:open ontoggle={rest}>
  <summary>
    <TabIcon of={icon} on={open} />
    <h2>{title}</h2>
    <span class="line">{line}</span>
    {#if flag}<span class="flag">{flag}</span>{/if}
    <svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
  </summary>
  <div class="in">{@render children()}</div>
</details>

<style>
  .part { overflow: clip; scroll-margin-top: calc(var(--top) + 4px); --ic: 20px; }
  .part:has(:global(.sw > .pick)) { overflow: visible; } /* the colour picker may stand out of its card */
  summary { display: flex; align-items: center; gap: 4px 11px; min-height: 60px; padding: 10px 20px; cursor: pointer; list-style: none; }
  summary::-webkit-details-marker { display: none; }
  .part[open] > summary { background: rgb(255 255 255 / 0.8); }
  :global([data-scheme="dark"]) .part[open] > summary { background: rgb(255 255 255 / 0.055); }
  h2 { flex: none; margin: 0; font-size: 19px; font-weight: 700; }
  .line { flex: 1; min-width: 0; font-size: 14.5px; color: var(--ink-soft); }
  .flag { flex: none; padding: 2px 11px; border-radius: 999px; background: var(--gold-soft); font-size: 13px; font-weight: 650; color: var(--ink); }
  .chev { flex: none; width: 15px; height: 15px; fill: none; stroke: var(--ink-soft); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  .part[open] > summary .chev { transform: rotate(180deg); }
  @media (hover: hover) and (pointer: fine) { summary:hover h2 { color: var(--accent); } }
  .in { padding: 4px 20px 16px; }
  .in > :global(.row) { padding-inline: 0; }
  .in > :global(.fold > summary) { --in: 0px; }
  .in > :global(.row::before), .in > :global(.fold > summary::before), .in > :global(.fold > .in::before) { left: 0; }
  .in > :global(.fold > .in > .row) { padding-right: 0; } /* a step in, and the controls stay in one line */
  @media (max-width: 720px) {
    summary { flex-wrap: wrap; padding-inline: 14px; }
    .in { padding-inline: 14px; }
    h2 { flex: 1; }
    .line { flex: 1 1 100%; order: 1; }
  }
</style>
