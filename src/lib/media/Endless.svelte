<!-- The rows without an end, under everything else on Watch and Read: five at a time, asked for two windows before he gets there.
     A row far from the window is only an empty place of its height, so a hundred rows weigh as much as six. -->
<script lang="ts">
  import { inBox } from "$lib/shell/keep.svelte";
  import { rowsOf, type Card, type Page } from "./endless-rows.svelte";
  import EndlessTile from "./EndlessTile.svelte";
  import KeyAsk from "./KeyAsk.svelte";
  import Shelf from "./Shelf.svelte";

  let { page }: { page: Page } = $props();
  // svelte-ignore state_referenced_locally
  const rows = rowsOf(page);
  rows.open();
  const wide = { watch: rows.key ? "AniList and TVmaze" : "AniList and TMDB", read: "AniList" };

  let list = $state<HTMLElement>(), foot = $state<HTMLElement>();
  let near = $state.raw(new Set<string>()); // the rows that are built
  let tall = $state(400); // how high a row is, as the last one said
  let io: IntersectionObserver | undefined;
  inBox(() => list, (root) => {
    const eye = new IntersectionObserver((es) => {
      const now = new Set(near);
      for (const e of es) {
        const el = e.target as HTMLElement, key = el.dataset.row!;
        if (e.isIntersecting) now.add(key); else { if (now.has(key) && el.offsetHeight > 200) tall = el.offsetHeight; now.delete(key); }
      }
      near = now;
    }, { root, rootMargin: "900px 0px" });
    for (const el of list!.querySelectorAll<HTMLElement>("[data-row]")) eye.observe(el);
    io = eye;
    const end = new IntersectionObserver((es) => { if ((at = es.at(-1)!.isIntersecting)) rows.more(); }, { root, rootMargin: "1800px 0px" });
    if (foot) end.observe(foot);
    return () => { eye.disconnect(); end.disconnect(); io = undefined; };
  });
  let at = $state(false); // the end is near the window
  $effect(() => { void rows.all; if (at && !rows.busy && !rows.problem) rows.more(); }); // still near after the last ones came
  // It could not come: once more by itself after a while, as AniList rests for a minute at most.
  $effect(() => { if (!at || !rows.problem || rows.busy) return; const t = setTimeout(() => rows.more(), 25_000); return () => clearTimeout(t); });
  const watched = (el: HTMLElement) => { io?.observe(el); return () => io?.unobserve(el); };
</script>

{#snippet tile(c: Card)}<EndlessTile {c} />{/snippet}

<div class="endless" bind:this={list} aria-label="More rows" role="region" aria-busy={rows.busy}>
  {#each rows.all as r, i (r.key + i)}
    <div class="slot" data-row={r.key + i} style:min-height="{tall}px" {@attach watched}>
      {#if near.has(r.key + i)}<Shelf title={r.title} keep="endless.{page}.{r.key}" items={r.cards} id={(c) => c.id} {tile} row plain />{/if}
    </div>
  {/each}
  {#if rows.busy}<Shelf title="More" items={undefined} id={(c: Card) => c.id} {tile} row plain wait={8} />{/if}
  <div bind:this={foot} class="foot">
    {#if rows.problem}<p role="status">{rows.problem}</p><button class="btn sm" onclick={() => rows.more()}>Try again</button>
    {:else if rows.end}<p>That is all for today. Tomorrow has other rows.</p>{/if}
    {#if rows.key && rows.all.length}<div class="key"><span>Films and new series need a free TMDB key.</span> <KeyAsk of="tmdb" ondone={() => { rows.fresh(); rows.more(); }} /></div>{/if}
    {#if rows.all.length}<p class="from">From {wide[page]}.</p>{/if}
  </div>
</div>

<style>
  .slot > :global(.shelf) { animation: none; } /* it is built out of sight: an entrance would only show when he scrolls fast */
  .foot { display: grid; justify-items: start; gap: 10px; min-height: 60px; padding-bottom: 10px; }
  .foot p { margin: 0; color: var(--ink-soft); }
  .foot .from { font-size: 13px; }
  :global(html[data-bg="pic"]) .foot :is(p, .key) { color: var(--ink); }
</style>
