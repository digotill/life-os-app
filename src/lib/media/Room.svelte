<!-- The page of Watch and of Read: each gives its own things to it, and every part stands at the same place in both.
     The title they are in the middle of, a field that finds, a row for each kind they have, the plan beside the picks, and the scores.
     "Show all" of the plan, the picks or the scores opens the whole list in place of the page; Back and Escape close it. -->
<script lang="ts" generics="T extends { of: string; name: string }">
  import { DOWNLOADS } from "./from-web";
  import { tick, untrack, type Snippet } from "svelte";
  import { leftAt, swap } from "$lib/motion";
  import { onPhone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import Later from "$lib/ui/Later.svelte";
  import Add from "./Add.svelte";
  import AddBox, { type What } from "./AddBox.svelte";
  import Banner, { type Stage } from "./Banner.svelte";
  import Find from "./Find.svelte";
  import Line from "./Line.svelte";
  import ForYou from "./ForYou.svelte";
  import History from "./History.svelte";
  import Plan from "./Plan.svelte";
  import Shelf from "./Shelf.svelte";
  import { inner } from "./dialog";
  import { ask } from "./history-ask.svelte";
  import { closes } from "$lib/shell/first.svelte";

  let { page, stage, before = "", mine, id, tile, onopen, rows, none, load, extra, after, failed = false }: {
    page: "watch" | "read"; /** what stands on top; none while the list is read, null for nothing */ stage: Stage | null | undefined;
    /** the title on top last time, so the page opens in its colours */ before?: string; mine: T[] | undefined; id: (x: T) => string; tile: Snippet<[T]>; onopen: (x: T) => void;
    /** one row for each kind, in this order; `wait` is how many it had last time */ rows: { v: string; title: string; wait: number }[]; /** what the page says with nothing in it */ none: string;
    /** reads the files again after something was added */ load: () => unknown; /** more behind Add */ extra?: Snippet; /** more rows, under the others */ after?: Snippet; /** his files could not be read, and there are none of before */ failed?: boolean;
  } = $props();

  const T = $derived({
    watch: { h: "Your watch list", none: "The film or show you are in will stand here.", file: "watch", kind: "watched" } as const,
    read: { h: "Your comics", none: "The title you are reading will stand here.", file: "reading", kind: "read" } as const,
  }[page]);

  let box = $state<HTMLElement>();
  // A row stands while it has something, and while its things are read when it had some last time.
  const has = $derived(mine && Object.fromEntries(rows.map((r) => [r.v, mine.filter((x) => x.of === r.v)])));
  const here = $derived(failed ? [] : rows.filter((r) => (has ? has[r.v].length : r.wait)));

  type View = "" | "plan" | "picks" | "scores";
  // svelte-ignore state_referenced_locally
  let view = $state<View>(ask.kind === T.kind ? "scores" : "");
  $effect(() => { if (ask.n && ask.kind === T.kind) untrack(() => view !== "scores" && go("scores")); }); // "Mark as watched" goes on in the form of the scores
  const NAMES = { plan: "your plan", picks: "picked for you", scores: "your scores" };
  /** Opens a whole list, and goes back to the button that opened it. */
  const go = (to: View) => swap(async () => {
    const from = view;
    view = to;
    await tick();
    if (!to && from) requestAnimationFrame(() => box?.querySelector<HTMLElement>(`[aria-label="Show all of ${NAMES[from]}"]`)?.focus({ preventScroll: true }));
  });
  $effect(() => (view ? onBack(() => go("")) : undefined));

  let adding = $state<What>(), adds = $state<{ button: () => HTMLElement | null | undefined }>();
  const ADD = $derived<[What, string][]>({
    watch: [["movie", "Film"], ["series", "Series"], ["anime", "Anime"], ["video", "Video"], ["channel", "Channel or playlist"]].filter(([w]) => DOWNLOADS || !["video", "channel"].includes(w)) as [What, string][],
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
{#if view}
  <section class="whole" use:inner={{ was: leftAt() }} aria-label={NAMES[view]}>
    <button class="btn sm back" onclick={() => go("")}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>
    {#if view === "plan"}<Plan file={T.file} />{:else if view === "picks"}<ForYou {page} />{:else}<History kind={T.kind} />{/if}
  </section>
{:else}
  <div bind:this={box}>
    <Line>
      <Find {page} own={mine} {onopen} />
      {#if !onPhone()}<Add bind:this={adds} choices={ADD} onpick={(w) => (adding = w)} {extra} />{/if}
    </Line>
    {#if failed}<Banner title={T.h} kind={page} scene={page} plain note="Your files could not be read now." />{:else if stage}<Banner {...stage} scene={page} />{:else if stage === undefined && before}<Banner title={before} scene={page} />{:else}<Banner title={T.h} kind={page} scene={page} plain note={stage === undefined ? "" : T.none} />{/if}
    {#each here as r, i (r.v)}
      <Shelf title={r.title} keep="yours.{page}.{r.v}" tell={i ? undefined : page === "watch" ? "Films, series and videos on this PC." : "Manga and comics, with the chapters you read."} items={has && has[r.v]} {id} {tile} row wait={r.wait} d={110 + i * 30} />
    {:else}
      {#if !failed && (!mine || !mine.length)}<Shelf title="Yours" keep="yours.{page}" tell="What you have on this PC stands here." items={mine} {id} {tile} row wait={1} d={110} empty={none} />{/if}
    {/each}
    {@render after?.()}
    <div class="cols">
      <div class="half"><Later><Plan file={T.file} short onall={() => go("plan")} /></Later></div>
      <div class="half"><Later><ForYou {page} short onall={() => go("picks")} /></Later></div>
    </div>
    <Later><History kind={T.kind} short onall={() => go("scores")} /></Later>
  </div>
  {#if adding}<AddBox what={adding} back={plus} {load} onclose={() => (adding = undefined)} />{/if}
{/if}

<style>
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .cols { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; margin-bottom: 16px; }
  .half { height: calc(38px + 42px + 4 * 72px);}
  .back { margin-bottom: 18px; }
  .whole :global(.media-h) { margin-top: 0; }
  @media (max-width: 720px) {
    .cols { grid-template-columns: minmax(0, 1fr); gap: 12px; margin-bottom: 12px; }
    .half { height: calc(30px + 52px + 4 * 72px);}
  }
</style>
