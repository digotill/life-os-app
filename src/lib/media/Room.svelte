<!-- The one page of Media: Watch, Read and Games give their own things to it, and each part stands at the same place in all three.
     The title they are in the middle of, a field that finds, a row for each kind they have, the plan beside the picks, and the scores.
     "Show all" of the plan, the picks or the scores opens the whole list in place of the page; Back and Escape close it. -->
<script lang="ts" generics="T extends { of: string; name: string }">
  import { tick, untrack, type Snippet } from "svelte";
  import { leftAt, swap } from "$lib/motion";
  import { onPhone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import Later from "$lib/ui/Later.svelte";
  import { pop } from "$lib/ui/pop";
  import AddBox, { type What } from "./AddBox.svelte";
  import Banner from "./Banner.svelte";
  import Find from "./Find.svelte";
  import ForYou from "./ForYou.svelte";
  import History from "./History.svelte";
  import Plan from "./Plan.svelte";
  import Shelf from "./Shelf.svelte";
  import { inner } from "./dialog";
  import { ask } from "./history-ask.svelte";
  import { closes } from "$lib/shell/first.svelte";

  let { page, stage, before = "", mine, id, tile, onopen, rows, none, load, folder, extra, time, after }: {
    page: "watch" | "read" | "games"; /** what stands on top; none while the list is read, null for nothing */ stage: { title: string; kind: string; art?: string; tall?: string; top: string; note: string; ratio?: number; cta: string; onplay: () => void } | null | undefined;
    /** the title on top last time, so the page opens in its colours */ before?: string; mine: T[] | undefined; id: (x: T) => string; tile: Snippet<[T]>; onopen: (x: T) => void;
    /** one row for each kind, in this order; `wait` is how many it had last time */ rows: { v: string; title: string; wait: number }[]; /** what the page says with nothing in it */ none: string;
    /** reads the files again after something was added */ load: () => unknown; /** adds a folder with games */ folder?: () => void; /** more behind Add */ extra?: Snippet; time?: Snippet; /** more rows, under the others */ after?: Snippet;
  } = $props();

  const T = $derived({
    watch: { h: "Your watch list", none: "The film or show you are in will stand here.", file: "watch", kind: "watched" } as const,
    read: { h: "Your comics", none: "The title you are reading will stand here.", file: "reading", kind: "read" } as const,
    games: { h: "Your games", none: "The game you played last will stand here.", file: "games", kind: "played" } as const,
  }[page]);

  let box = $state<HTMLElement>();
  // A row stands while it has something, and while its things are read when it had some last time.
  const has = $derived(mine && Object.fromEntries(rows.map((r) => [r.v, mine.filter((x) => x.of === r.v)])));
  const here = $derived(rows.filter((r) => (has ? has[r.v].length : r.wait)));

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

  let more = $state(false), panel = $state<HTMLElement>(), adding = $state<What>();
  const ADD = $derived<[What | "folder", string][]>({
    watch: [["movie", "Film"], ["series", "Series"], ["anime", "Anime"], ["video", "Video"], ["channel", "Channel or playlist"]] as [What, string][],
    read: [["comic", "Comic"], ["manga", "Manga"]] as [What, string][],
    games: [["game", "Game"], ["folder", "Folder with games"]] as [What | "folder", string][],
  }[page]);
  const plus = () => panel?.querySelector<HTMLElement>("button");
  function choose(what: What | "folder") { more = false; plus()?.focus(); if (what === "folder") folder?.(); else adding = what; }
  $effect(() => (more ? onBack(() => (more = false)) : undefined));
  closes(() => view || more, () => { more = false; if (view) return go(""); });
  const away = (e: PointerEvent) => { if (more && !panel?.contains(e.target as Node)) more = false; };
  /** Up and Down go through the menu of Add, and not down the page. */
  function step(e: KeyboardEvent) {
    const all = [...panel!.querySelectorAll<HTMLElement>("button")].slice(1), at = all.indexOf(document.activeElement as HTMLElement);
    const to = { ArrowDown: at + 1, ArrowUp: at < 0 ? -1 : at - 1, Home: 0, End: -1 }[e.key];
    if (!more || to === undefined || (e.target as Element).matches("input, select, [role=combobox]")) return;
    e.preventDefault();
    all[(to + all.length) % all.length]?.focus();
  }
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented || document.querySelector("[role=dialog]:not([inert] *)")) return;
    if (more) { e.preventDefault(); more = false; panel?.querySelector("button")?.focus(); }
    else if (view) { e.preventDefault(); go(""); }
  }
</script>

<svelte:window onkeydown={key} onpointerdown={away} />

<h1 class="sr">{T.h}</h1>
{#if view}
  <section class="whole" use:inner={{ was: leftAt() }} aria-label={NAMES[view]}>
    <button class="btn sm back" onclick={() => go("")}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>
    {#if view === "plan"}<Plan file={T.file} />{:else if view === "picks"}<ForYou {page} />{:else}<History kind={T.kind} />{/if}
  </section>
{:else}
  <div bind:this={box}>
    {#if stage}<Banner {...stage} scene={page} />{:else if stage === undefined && before}<Banner title={before} scene={page} />{:else}<Banner title={T.h} kind={page} scene={page} plain note={stage === undefined ? "" : T.none} />{/if}
    <div class="line">
      <Find {page} own={mine} {onopen} />
      {@render time?.()}
      {#if !onPhone()}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="more" bind:this={panel} onkeydown={step}>
          <button class="btn" aria-expanded={more} aria-haspopup="true" onclick={() => (more = !more)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>Add</button>
          {#if more}
            <div class="float adds" role="group" aria-label="Add" transition:pop>
              {#each ADD as [v, label] (v)}<button class="one" onclick={() => choose(v)}>{label}</button>{/each}
              {@render extra?.()}
            </div>
          {/if}
        </div>
      {/if}
    </div>
    {#each here as r, i (r.v)}
      <Shelf title={r.title} keep="yours.{page}.{r.v}" tell={i ? undefined : page === "watch" ? "Films, series and videos on this PC." : page === "read" ? "Manga and comics, with the chapters you read." : "Games on this PC, with the time you played."} items={has && has[r.v]} {id} {tile} row wait={r.wait} d={110 + i * 30} />
    {:else}
      {#if !mine || !mine.length}<Shelf title="Yours" keep="yours.{page}" tell="What you have on this PC stands here." items={mine} {id} {tile} row wait={1} d={110} empty={none} />{/if}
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
  .line { display: flex; align-items: flex-start; gap: 12px; margin: 0 0 26px; position: relative; z-index: 3; }
  .line > :global(.seek) { flex: 1; min-width: 0; margin: 0; }
  .more { position: relative; }
  .line > :global(.btn), .more > .btn { min-height: 42px; }
  .adds { position: absolute; top: calc(100% + 8px); right: 0; z-index: 3; display: grid; gap: 2px; width: max-content; min-width: 210px; max-width: min(340px, 80vw); padding: 8px; border-radius: 20px; transform-origin: calc(100% - 40px) 0; }
  .one { min-height: 40px; padding: 6px 14px; text-align: left; border-radius: 13px; }
  .one:hover { background: var(--hover); }

  .cols { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 34px 40px; margin-bottom: 34px; }
  .half { height: calc(42px + 4 * 72px); } /* the heading and four rows, also while they are read */
  .back { margin-bottom: 18px; }
  .whole :global(.media-h) { margin-top: 0; }
  @media (max-width: 720px) {
    .line { margin-bottom: 20px; }
    .line { flex-wrap: wrap; gap: 8px; }
    .line > :global(.seek) { flex: 1 1 200px; }
    .line > :global(.btn), .more > .btn, .one { min-height: 44px; }
    .cols { grid-template-columns: minmax(0, 1fr); gap: 26px; margin-bottom: 26px; }
    .half { height: calc(52px + 4 * 72px); }
  }
</style>
