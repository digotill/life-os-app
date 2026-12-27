<!-- One note on the wall: its title and its first lines, or all of it. -->
<script lang="ts">
  import type { Note } from "./mind";
  import Marked from "./Marked.svelte";
  import Tile from "./Tile.svelte";
  import { peek } from "./notes-logic";

  let { n, words, open, rise, delay, onopen, onpin, onturn }: { n: Note; words: string[]; open: boolean; rise: boolean; delay: number; onopen: () => void; onpin: () => void; onturn: () => void } = $props();
</script>

<Tile file={n.file} title={n.title} pinned={n.pinned} {open} more={peek(n.body, words) !== n.body} text={n} {rise} {delay} {onopen} {onpin} {onturn} tell="One note; press it to read, or pin it on top.">
  {#snippet children(full)}
    <h2 data-cut="2"><Marked text={n.title} {words} /></h2>
    <p data-cut="5">{#if n.body}<Marked text={full ? n.body : peek(n.body, words)} {words} />{:else}Empty note{/if}</p>
  {/snippet}
</Tile>

<style>
  p { margin: 8px 0 0; font-size: 14.5px; line-height: 1.5; color: var(--ink-soft); overflow-wrap: anywhere; white-space: pre-line; }
</style>
