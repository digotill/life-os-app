<!-- A big game that is out, a big sale or a free game. A press opens its page in the shop. -->
<script lang="ts">
  import Cover from "$lib/media/Cover.svelte";
  import { url } from "$lib/media/library";
  import { openLink } from "./updates.svelte";
  import { outLabel } from "./logic";
  import type { Out } from "./types";
  let { o }: { o: Out } = $props();
</script>

{#snippet inside()}
  <span class="pic"><Cover title={o.title} fill art={o.cover ? url(o.cover) : ""} /></span>
  <span class="text">
    <span class="over">{outLabel(o)}</span>
    <span class="title">{o.title}</span>
    <span class="say">{o.line}</span>
  </span>
{/snippet}

{#if o.url}<button class="out" onclick={() => openLink(o.url!)}>{@render inside()}</button>{:else}<div class="out">{@render inside()}</div>{/if}

<style>
  .out { display: flex; align-items: center; gap: 18px; width: 100%; min-width: 0; padding: 0; text-align: left; border-radius: 14px; }
  .pic { position: relative; flex: none; width: 116px; transition: transform 200ms var(--ease-out); }
  button:active .pic { transform: scale(0.97); }
  .text { flex: 1; min-width: 0; display: grid; gap: 4px; overflow-wrap: anywhere; }
  .over { font-size: 13px; font-weight: 700; color: var(--updates); }
  .title { padding-bottom: 2px; margin-bottom: -2px; text-wrap: balance; font-size: 18px; font-weight: 700; line-height: 1.25; letter-spacing: -0.01em; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 4; line-clamp: 4; overflow: hidden; }
  .say { font-size: 14.5px; line-height: 1.4; color: var(--ink-soft); }
  @container updates (max-width: 1100px) { .out { gap: 14px; } .pic { width: 98px; } }
  @media (hover: hover) and (pointer: fine) { button:hover .title { color: var(--updates); } }
  @media (max-width: 720px) { .out { gap: 14px; } .pic { width: 84px; } .title { font-size: 17px; } }
  @media (prefers-reduced-motion: reduce) { .pic { transition: none; } }
</style>
