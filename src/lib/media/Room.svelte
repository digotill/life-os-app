<!-- The page of Watch and of Read: each gives its own things to it, and every part stands at the same place in both.
     The title they are in the middle of, large, then rows: what they began, the plan and the scores, one for each kind they have, what is picked
     for them, and rows without an end. No row has "Show all": it goes round, and the name of the plan or the scores opens the whole list in place
     of the page. Enter in the search opens a page of cards. Back and Escape close both. -->
<script module lang="ts">
  type View = "" | "plan" | "scores" | "search";
  const stood: Partial<Record<"watch" | "read", View>> = {}; // the whole list that a title was opened from: Back leads there
  const words: Partial<Record<"watch" | "read", string>> = {}; // what was looked for on that page of cards
</script>

<script lang="ts" generics="T extends { of: string; name: string }">
  import { setContext, tick, type Snippet } from "svelte";
  import { leftAt, swap } from "$lib/motion";
  import { onPhone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import Later from "$lib/ui/Later.svelte";
  import Add from "./Add.svelte";
  import AddBox, { type What } from "./AddBox.svelte";
  import type { Stage } from "./Banner.svelte";
  import Endless from "./Endless.svelte";
  import Find from "./Find.svelte";
  import Line from "./Line.svelte";
  import { LATER } from "./foryou-logic";
  import ForYou from "./ForYou.svelte";
  import Hero from "./Hero.svelte";
  import History from "./History.svelte";
  import Plan from "./Plan.svelte";
  import Results from "./Results.svelte";
  import Shelf from "./Shelf.svelte";
  import { inner } from "./dialog";
  import { closes } from "$lib/shell/first.svelte";

  let { page, stage, before = "", mine, id, tile, onopen, rows, none, load, extra, first, after, failed = false, problem = "" }: {
    page: "watch" | "read"; /** what stands on top; none while the list is read, null for nothing */ stage: Stage | null | undefined;
    /** the title on top last time, so the page opens in its colours */ before?: string; mine: T[] | undefined; id: (x: T) => string; tile: Snippet<[T]>; onopen: (x: T) => void;
    /** one row for each kind, in this order; `wait` is how many it had last time */ rows: { v: string; title: string; wait: number }[]; /** what the page says with nothing in it */ none: string;
    /** reads the files again after something was added */ load: () => unknown; /** more behind Add */ extra?: Snippet; /** a row over the others */ first?: Snippet; /** more rows, under them */ after?: Snippet; /** his files could not be read, and there are none of before */ failed?: boolean; /** what went wrong, in words */ problem?: string;
  } = $props();

  const T = $derived({
    watch: { h: "Your watch list", none: "The film or show you are in will stand here.", file: "watch", kind: "watched" } as const,
    read: { h: "Your comics", none: "The title you are reading will stand here.", file: "reading", kind: "read" } as const,
  }[page]);

  setContext("flat", true); // the rows lie on the wallpaper, with no card behind them (Shelf)
  setContext("round", true); // and go round, with no "Show all"

  let box = $state<HTMLElement>();
  // A row stands while it has something, and while its things are read when it had some last time.
  const has = $derived(mine && Object.fromEntries(rows.map((r) => [r.v, mine.filter((x) => x.of === r.v)])));
  const here = $derived(failed ? [] : rows.filter((r) => (has ? has[r.v].length : r.wait)));

  // svelte-ignore state_referenced_locally
  let view = $state<View>(stood[page] ?? "");
  $effect(() => { stood[page] = view; });
  const NAMES = $derived({ plan: LATER[T.file].toLowerCase(), scores: "your ratings", search: "" });
  /** Opens a whole list, and goes back to the button that opened it. */
  const go = (to: View) => swap(async () => {
    const from = view;
    view = to;
    await tick();
    if (!to && from) requestAnimationFrame(() => box?.querySelector<HTMLElement>(`[aria-label="Show all of ${NAMES[from]}"]`)?.focus({ preventScroll: true }));
  });
  $effect(() => (view ? onBack(() => go("")) : undefined));
  // svelte-ignore state_referenced_locally
  let q = $state(words[page] ?? "");
  $effect(() => { words[page] = q; });
  /** Enter in the search. Nothing in the field shuts the page of cards again. */
  function look(to: string) {
    if (to) { q = to; if (view !== "search") go("search"); }
    else if (view === "search") go("");
  }

  let adding = $state<What>(), adds = $state<{ button: () => HTMLElement | null | undefined }>();
  const ADD = $derived<[What, string][]>({
    watch: [["movie", "Film"], ["series", "Series"], ["anime", "Anime"], ["video", "Video"]] as [What, string][],
    read: [["comic", "Comic"], ["manga", "Manga"]] as [What, string][],
  }[page]);
  const plus = () => adds?.button();
  closes(() => view, () => go(""));
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented || !view || document.querySelector("[role=dialog]:not([inert] *)")) return;
    e.preventDefault(); go("");
  }
</script>

<svelte:window onkeydown={key} />

<h1 class="sr">{T.h}</h1>
{#if view && view !== "search"}
  <section class="whole" use:inner={{ was: leftAt() }} aria-label={NAMES[view]}>
    <button class="btn sm back" onclick={() => go("")}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>
    {#if view === "plan"}<Plan file={T.file} />{:else}<History kind={T.kind} />{/if}
  </section>
{:else}
  <div bind:this={box}>
    <Line>
      <Find {page} own={mine} {onopen} onall={look} whole={view === "search"} start={view === "search" ? q : ""} />
      {#if !onPhone()}<Add bind:this={adds} choices={ADD} onpick={(w) => (adding = w)} {extra} />{/if}
    </Line>
    {#if view === "search"}
      <div use:inner={{ was: leftAt() }}><Results {page} {q} own={mine} {id} {tile} /></div>
    {:else}
    {#if failed}<Hero title={T.h} scene={page} plain note={problem || "Your files could not be read now."}>{#snippet acts()}<button class="btn" onclick={() => load()}>Try again</button>{/snippet}</Hero>{:else if stage}{#key stage.title}<Hero {...stage} scene={page} />{/key}{:else if stage === undefined && before}<Hero title={before} scene={page} />{:else}<Hero title={T.h} scene={page} plain note={stage === undefined ? "" : T.none} />{/if}
    {#if problem && !failed}<p class="problem" role="alert">{problem}</p>{/if}
    {@render first?.()}
    <Plan file={T.file} row onall={() => go("plan")} />
    <History kind={T.kind} short onall={() => go("scores")} />
    {#each here as r, i (r.v)}
      <Shelf title={r.title} keep="yours.{page}.{r.v}" items={has && has[r.v]} {id} {tile} row wait={r.wait} d={110 + i * 30} />
    {:else}
      {#if !failed && (!mine || !mine.length)}<Shelf title="Yours" keep="yours.{page}" items={mine} {id} {tile} row wait={1} d={110} empty={none} />{/if}
    {/each}
    {@render after?.()}
    <Later><ForYou {page} open /><Endless {page} /></Later>
    {/if}
  </div>
  {#if adding}<AddBox what={adding} back={plus} {load} onclose={() => (adding = undefined)} />{/if}
{/if}

<style>
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .problem { margin: 0 0 18px; font-size: 16px; color: var(--accent); }
  .back { margin-bottom: 18px; }
  .whole :global(.media-h) { margin-top: 0; }
</style>
