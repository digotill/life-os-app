<!-- What Enter in the search opens: a card for everything with that name, what he has himself first, and under it what is like the first one.
     It stands in place of the rows, and follows the field while he types on. -->
<script lang="ts" generics="T extends { name: string }">
  import type { Snippet } from "svelte";
  import { slug } from "./cover-logic";
  import { findAll, foundOf, type Card, type Finds, type Page } from "./endless-rows.svelte";
  import EndlessTile from "./EndlessTile.svelte";
  import { listed } from "./games-logic";
  import KeyAsk from "./KeyAsk.svelte";
  import Shelf from "./Shelf.svelte";

  let { page, q, own = [], id, tile: mine }: { page: Page; q: string; own?: T[]; id: (x: T) => string; tile: Snippet<[T]> } = $props();
  // svelte-ignore state_referenced_locally
  let finds = $state.raw<Finds | undefined>(foundOf(page, q)), of = $state(finds ? q : ""), problem = $state(""), busy = $state(!finds);
  let turn = 0;
  async function ask(text = q) {
    const me = ++turn;
    busy = true; problem = "";
    try { const f = await findAll(page, text); if (me === turn) { finds = f; of = text; } } catch (e) { if (me === turn) { finds = undefined; problem = String(e); } }
    if (me === turn) busy = false;
  }
  $effect(() => { ask(q); return () => { turn++; }; });
  const has = $derived(listed(own, "played", q));
  const names = $derived(new Set(has.map((x) => slug(x.name))));
  const cards = $derived(finds?.cards.filter((c) => !names.has(slug(c.title))));
</script>

{#snippet tile(c: Card)}<EndlessTile {c} said />{/snippet}
{#snippet like(c: Card)}<EndlessTile {c} />{/snippet}

<section class="results" aria-label="Results for {q}" aria-busy={busy}>
  {#if has.length}<Shelf title="Yours" keep="results.own" items={has} {id} tile={mine} />{/if}
  {#if problem}<div class="say"><p role="alert">{problem}</p><button class="btn sm" onclick={() => ask()}>Try again</button></div>
  {:else if cards && !cards.length && !busy}<p class="say" role="status">{has.length ? "Nothing else has this name." : `Nothing is called “${of}”. Look at the letters, or try a part of the name.`}</p>
  {:else}<div class:old={busy && !!finds}><Shelf title="Results for “{of || q}”" keep="results.all" items={cards} id={(c) => c.id} {tile} wait={12} /></div>{/if}
  {#if finds?.problem}<p class="say">{finds.problem}</p>{/if}
  {#if finds?.more.length}<div class:old={busy}><Shelf title="More like" it={finds.like} keep="results.more.{of}" items={finds.more} id={(c) => c.id} tile={like} row plain /></div>{/if}
  {#if finds?.key}<div class="say"><span>Films need a free TMDB key.</span> <KeyAsk of="tmdb" ondone={() => ask()} /></div>{/if}
</section>

<style>
  .results { min-height: 70vh; padding-top: 12px; }
  .old { opacity: 0.5; transition: opacity 160ms var(--ease-out); } /* the answer to older letters, until the new one is here */
  .say { margin: 0 0 24px; }
  .say p { margin: 0 0 10px; }
</style>
