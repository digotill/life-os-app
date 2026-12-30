<!-- "New in AI": all that the channel AI Search told about in the last week, each with its own page and its minute in the video (updates/tube.rs).
     Closed it shows some of each kind. A kind, or "Show all", opens the rest. -->
<script lang="ts">
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import { url } from "$lib/media/library";
  import { KINDS, someOf } from "./logic";
  import type { Find } from "./types";
  import { openLink } from "./updates.svelte";

  let { finds }: { finds: Find[] } = $props();
  const FEW = 6;
  let kind = $state<Find["kind"] | "">(""), all = $state(false);
  let lost = $state<string[]>([]); // pictures whose file is gone
  const kinds = $derived(KINDS.filter(([k]) => finds.some((f) => f.kind === k)));
  const now = $derived(kinds.some(([k]) => k === kind) ? kind : "");
  const shown = $derived(now ? finds.filter((f) => f.kind === now) : all ? finds : someOf(finds, FEW));
</script>

<section class="card" aria-label="New in AI">
  <header>
    <h2 class="media-h">New in AI</h2>
    {#if kinds.length > 1}
      <div class="kinds" role="group" aria-label="Kind">
        {#each kinds as [k, name] (k)}<button class="chip" aria-pressed={now === k} onclick={() => (kind = now === k ? "" : k)}>{name}</button>{/each}
      </div>
    {/if}
  </header>
  <ul>
    {#each shown as f (f.url)}
      <li>
        <button class="find" onclick={() => openLink(f.url)}>
          <span class="pic">{#if f.picture && !lost.includes(f.picture)}<img src={url(f.picture)} alt="" draggable="false" decoding="async" loading="lazy" onerror={() => (lost = [...lost, f.picture!])} />{:else}<TabIcon of="/updates#ai" />{/if}</span>
          <span class="says"><b>{f.name}</b>{#if f.what}<span class="what">{f.what}</span>{/if}</span>
        </button>
        {#if f.watch !== f.url}<button class="btn sm" aria-label="Watch {f.name}{f.at ? ` at ${f.at}` : ''}" onclick={() => openLink(f.watch)}>{f.at || "Watch"}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.4v9.2l7.4-4.6z" /></svg></button>{/if}
      </li>
    {/each}
  </ul>
  <footer>
    <span>From the videos of AI Search</span>
    {#if !now && finds.length > FEW}<button class="btn sm" onclick={() => (all = !all)}>{all ? "Show fewer" : `Show all ${finds.length}`}</button>{/if}
  </footer>
</section>

<style>
  .card { margin-top: 18px; padding: 18px 20px 14px; }
  header { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 20px; margin-bottom: 10px; }
  h2 { margin: 0; }
  .kinds { display: flex; flex-wrap: wrap; gap: 8px; }
  .chip { min-height: 36px; padding: 4px 14px; border: 1px solid var(--card-line); border-radius: 999px; font-size: 14.5px; font-weight: 600; color: var(--ink-soft); }
  .chip[aria-pressed="true"] { background: color-mix(in oklab, var(--updates) 14%, transparent); border-color: color-mix(in oklab, var(--updates) 34%, transparent); color: var(--ink); }
  ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(400px, 100%), 1fr)); gap: 4px 20px; margin: 0 -8px; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .find { flex: 1; min-width: 0; display: flex; align-items: center; gap: 14px; min-height: 84px; padding: 8px; border-radius: 14px; text-align: left; }
  .find:active { background: var(--hover); }
  .pic { --ic: 26px; --ic-m: 0; --ic-lit: var(--ink-soft); flex: none; display: grid; place-items: center; width: 112px; height: 68px; border-radius: 10px; overflow: hidden; background: var(--soft); }
  img { width: 100%; height: 100%; object-fit: cover; }
  .says { min-width: 0; display: grid; gap: 1px; }
  b { font-size: 16px; line-height: 1.3; overflow-wrap: anywhere; }
  .what { font-size: 14px; line-height: 1.35; color: var(--ink-soft); overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .btn { flex: none; display: inline-flex; align-items: center; gap: 6px; font-variant-numeric: tabular-nums; }
  .btn svg { width: 12px; height: 12px; fill: currentColor; }
  footer { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 40px; margin-top: 6px; font-size: 13.5px; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .find:hover { background: var(--hover); } .chip[aria-pressed="false"]:hover { background: var(--soft); color: var(--ink); } }
  @media (max-width: 720px) { .card { margin-top: 12px; padding: 14px; } .chip, .btn { min-height: 44px; } .pic { width: 84px; height: 60px; } }
</style>
