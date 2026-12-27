<!-- The page of one title he has as files: a film, a series, an anime, a manga or a comic. On top its picture with how far he is and one button,
     under it what is in it, and beside that his score and what is known of it. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { url, type Entry } from "./library";
  import { lengths, prog } from "./progress.svelte";
  import { counted, resumeIndex } from "./lib-logic";
  import { beganAt, begunOf, ctaOf, doneOf, factsOf, isRead, kindWord, saidOf } from "./said-logic";
  import { wideOf } from "./covers.svelte";
  import { duration } from "./thumbs";
  import { onPhone } from "$lib/phone";
  import { inner } from "./dialog";
  import { leftAt } from "$lib/motion";
  import Banner from "./Banner.svelte";
  import EpisodeRows from "./EpisodeRows.svelte";
  import Facts from "./Facts.svelte";
  import Score from "./Score.svelte";
  import Two from "./Two.svelte";
  import WatchOn from "./WatchOn.svelte";

  let { title, onback, onplay, onhistory, onmark, tools, fix, more, off = () => false, why = () => "", hint = "" }: {
    title: { name: string; /** movie, series, anime, manga or comic */ kind: string; items: Entry[] }; onback: () => void; onplay: (n: number) => void; onhistory: () => void; /** a tick on a row */ onmark?: (e: Entry) => void;
    /** more in the card with the score */ tools?: Snippet; /** what mends a file that cannot be opened */ fix?: Snippet<[Entry]>; /** what stands under a film, which has no rows */ more?: Snippet;
    /** cannot be opened */ off?: (e: Entry) => boolean; /** and why */ why?: (e: Entry) => string; hint?: string;
  } = $props();

  const kind = $derived(title.kind), items = $derived(title.items), read = $derived(isRead(kind)), film = $derived(kind === "movie");
  const at = $derived(resumeIndex(items, prog.map, beganAt(kind), (e) => !off(e))), e = $derived(items[at]);
  const going = $derived(begunOf(title, prog.map)), over = $derived(items.length > 0 && doneOf(items, prog.map) === counted(items).length);
  const long = (rel: string) => { lengths.ver; return lengths.get(rel) ?? 0; };
  const said = $derived(saidOf(title, at, going, prog.map, long)), shut = $derived(!e || off(e));
  // The length of the file that the button opens. Only of one that is on this PC for sure, or that he opened before: to read another would download it.
  $effect(() => {
    if (read || !e || e.bad || lengths.get(e.rel) || !(e.cloud === false && !onPhone()) && (prog.map[e.rel]?.pos ?? 0) < 5) return;
    const { rel, path } = e;
    duration(url(path)).then((d) => lengths.set(rel, d), () => {});
  });
</script>

{#snippet side()}
  <section class="card facts" aria-label="About {title.name}" data-tell="Your score, and what is known of it.">
    <Score kind={read ? "read" : "watched"} title={title.name} tag={kind} />
    <Facts list={factsOf(title, prog.map, long)} />
    <div class="acts"><button class="btn" onclick={onhistory}>Mark as {read ? "read" : "watched"}</button>{@render tools?.()}</div>
    <WatchOn title={title.name} {kind} quiet />
  </section>
{/snippet}

<section class="show" use:inner={{ was: leftAt(), grow: `cover:${title.name}` }} aria-label={title.name}>
  {#key title.name}
    <Banner title={title.name} {kind} scene={read ? "read" : "watch"} grow="cover:{title.name}" art={e?.art && url(e.art)} top={kindWord(kind)} note={(film && why(e)) || said.note} ratio={said.ratio} cta={ctaOf(title, prog.map)} off={shut} onplay={() => !shut && onplay(at)} {onback}>
      {#snippet acts()}{#if film && fix}{@render fix(e)}{/if}{/snippet}
    </Banner>
    {#if film && !more}{@render side()}
    {:else}
      <Two {side}>
        {#if film}{@render more?.()}{:else}<EpisodeRows {kind} {items} now={going && !over ? at : -1} wide={wideOf(title.name)} {why} {off} {fix} {onplay} {onmark} />{#if hint}<p>{hint}</p>{/if}{/if}
      </Two>
    {/if}
  {/key}
</section>

<style>
  .show { margin-bottom: 16px; }
  .facts { display: grid; gap: 18px; padding: 18px 20px 20px; }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
  p { margin: 0 20px; font-size: 14px; color: var(--ink-soft); }
  @media (max-width: 720px) {
    .show :global(.two aside) { order: -1; } /* a list of 600 chapters would hide it */
    .facts { gap: 16px; padding: 14px 14px 16px; }
    p { margin: 0 14px; }
  }
</style>
