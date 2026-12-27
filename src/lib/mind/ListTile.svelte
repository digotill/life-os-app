<!-- One list on the wall: its name and the first lines to tick, or all of them. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { List } from "$lib/life/life";
  import type { Item } from "$lib/plan";
  import Marked from "./Marked.svelte";
  import Tile from "./Tile.svelte";
  import { linesFor } from "./notes-logic";

  let { l, words, open, rise, delay, onopen, onpin, onturn, ontick }: { l: List; words: string[]; open: boolean; rise: boolean; delay: number; onopen: () => void; onpin: () => void; onturn: () => void; ontick: (it: Item) => void } = $props();

  // Chosen again only for other words or another number of lines: a line that is ticked stays where it is, and can be unticked.
  const set = $derived(`${l.items.length}|${words.join(" ")}`);
  const at = $derived.by(() => { void set; return untrack(() => linesFor(l.items, words, Infinity)); });
  const lines = $derived(at.map((i) => l.items[i]).filter(Boolean));
  const FEW = 5;
</script>

<Tile file={l.file} title={l.name} pinned={l.pinned} {open} more={lines.length > FEW} text={l} {rise} {delay} {onopen} {onpin} {onturn} tell="One list; tick a line, or press it to see all.">
  {#snippet children(full)}
    <h2 data-cut="2"><Marked text={l.name} {words} /></h2>
    {#if lines.length}
      <ul>
        {#each full ? lines : lines.slice(0, FEW) as it (it.line)}
          <li class:done={it.done}>
            <button class="tick" role="checkbox" aria-checked={it.done} aria-label={it.text} onclick={() => ontick(it)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg></button>
            <span data-cut="2"><Marked text={it.text} {words} /></span>
          </li>
        {/each}
      </ul>
      {#if !full && lines.length > FEW}<p>{lines.length - FEW} more</p>{/if}
    {:else}<p>Nothing on it yet</p>{/if}
  {/snippet}
</Tile>

<style>
  ul { margin: 6px 0 0; padding: 0; list-style: none; }
  li { display: flex; align-items: flex-start; gap: 12px; padding: 6px 0; font-size: 14.5px; line-height: 1.45; }
  li span { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .done span { color: var(--ink-faint); text-decoration: line-through; }
  .done :global(mark) { color: var(--ink-soft); }
  .tick { position: relative; flex: none; width: 21px; height: 21px; border-radius: 50%; display: grid; place-items: center; border: 1.5px solid var(--ink-faint); color: transparent; transition: background-color 150ms var(--ease-out), border-color 150ms var(--ease-out), transform 120ms var(--ease-out); }
  .tick::after { content: ""; position: absolute; inset: -6px -8px; }
  .tick:active { transform: scale(0.9); }
  .tick svg { width: 13px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .done .tick { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); }
  p { margin: 6px 0 0; font-size: 13.5px; color: var(--ink-soft); }
  @media (max-width: 720px) {
    li { padding: 10px 0; font-size: 15.5px; }
    .tick { width: 24px; height: 24px; }
    .tick::after { inset: -10px -12px; }
  }
</style>
