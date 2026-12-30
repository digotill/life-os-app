<!-- Under the stories of Updates: the newest lines of your own feeds. The engine puts them on the page (updates/rows.rs). A press opens the place it came from. -->
<script lang="ts">
  import { ago } from "./logic";
  import type { FeedLine } from "./types";
  import { openLink } from "./updates.svelte";

  let { feeds, now }: { feeds: FeedLine[]; now: Date } = $props();
</script>

<section class="card" aria-label="From your websites">
  <h2 class="media-h">From your websites</h2>
  <ul>
    {#each feeds as l (l.url)}
      <li><button onclick={() => openLink(l.url)}><span class="t">{l.title}</span><span class="by">{l.source}{#if l.at}, {ago(l.at, now)}{/if}</span></button></li>
    {/each}
  </ul>
</section>

<style>
  .card { margin-top: 18px; padding: 18px 20px 12px; }
  h2 { margin: 0 0 8px; }
  ul { columns: 380px 2; column-gap: 28px; margin: 0 -12px; padding: 0; list-style: none; }
  li { break-inside: avoid; }
  button { display: grid; gap: 1px; width: 100%; min-height: 48px; padding: 7px 12px; border-radius: 12px; text-align: left; }
  button:active { background: var(--hover); }
  @media (hover: hover) and (pointer: fine) { button:hover { background: var(--hover); } }
  .t { font-size: 15.5px; font-weight: 600; line-height: 1.3; overflow-wrap: anywhere; }
  .by { font-size: 13.5px; color: var(--ink-soft); overflow-wrap: anywhere; }
  @media (max-width: 720px) { .card { margin-top: 12px; padding: 14px 14px 8px; } }
</style>
