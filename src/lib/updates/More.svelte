<!-- What a story shows when it is open: four more lines, where it comes from, Keep and Less of this for 30 days. Used by the big card and by every row. -->
<script lang="ts">
  import { up, keep, openLink } from "./updates.svelte";
  import { newIn } from "./logic";
  import Bars from "./Bars.svelte";
  import type { Story } from "./types";

  let { s, onless }: { s: Story; onless: () => void } = $props();
  const lines = $derived(up.more[s.id] ?? []);
  const kept = $derived(!!up.kept[s.id]);
</script>

<div class="more">
  {#if s.isNew}{@const n = newIn(s.isNew)}<p class="new"><b>{n.mark}:</b> {n.text}</p>{/if}
  {#if lines.length}
    {#each lines.slice(0, 4) as l, i (i)}<p>{l}</p>{/each}
  {:else if !up.more[s.id]}<Bars lines={4} />
  {:else}<p class="none">There is no more on this yet. The source has the whole story.</p>{/if}
  <div class="acts">
    {#if s.url}<button class="btn sm" onclick={() => openLink(s.url)}>Read it at {s.source || "the source"}</button>{/if}
    <button class="btn sm" aria-pressed={kept} onclick={() => keep(s.id)}>{kept ? "Kept in Notes" : "Keep"}</button>
    {#if s.topic}<button class="btn sm" onclick={onless}>Less of this for 30 days</button>{/if}
  </div>
</div>

<style>
  .more { padding: 6px 0 18px; max-width: 72ch; font-size: 16px; line-height: 1.5; color: var(--more-ink, var(--ink)); overflow-wrap: anywhere; }
  p { margin: 0 0 8px; }
  .new b { color: var(--more-mark, var(--updates)); }
  .none { color: var(--more-ink, var(--ink-soft)); }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 14px; }
  .btn { max-width: 100%; white-space: normal; overflow-wrap: anywhere; font-size: 13.5px; }
</style>
