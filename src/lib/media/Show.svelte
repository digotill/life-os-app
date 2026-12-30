<!-- The page of one title he has as files: a film, a series, an anime, a manga or a comic. On top its picture with what it is about, how far he is,
     one button and his stars. Under it what is in it, and last what is known of its files. -->
<script lang="ts">
  import { setContext, type Snippet } from "svelte";
  import { url, type Entry } from "./library";
  import { lengths, prog } from "./progress.svelte";
  import { counted, resumeIndex } from "./lib-logic";
  import { beganAt, begunOf, ctaOf, doneOf, factsOf, isRead, kindWord, saidOf } from "./said-logic";
  import { wideOf } from "./covers.svelte";
  import { duration } from "./thumbs";
  import { kindOf } from "./where-logic";
  import { onPhone } from "$lib/phone";
  import { inner } from "./dialog";
  import { leftAt } from "$lib/motion";
  import EpisodeRows from "./EpisodeRows.svelte";
  import Facts from "./Facts.svelte";
  import Hero from "./Hero.svelte";
  import Score from "./Score.svelte";
  import WatchOn from "./WatchOn.svelte";

  let { title, onback, onplay, onhistory, onmark, tools, fix, more, off = () => false, why = () => "", hint = "", grow }: {
    title: { name: string; /** movie, series, anime, manga or comic */ kind: string; items: Entry[] }; onback: () => void; onplay: (n: number) => void; /** "Mark as watched" */ onhistory: () => void; /** a tick on a row */ onmark?: (e: Entry) => void;
    /** more beside what is known of it */ tools?: Snippet; /** what mends a file that cannot be opened */ fix?: Snippet<[Entry]>; /** what stands under a film, which has no rows */ more?: Snippet;
    /** cannot be opened */ off?: (e: Entry) => boolean; /** and why */ why?: (e: Entry) => string; hint?: string; /** the name of the cover it came out of */ grow?: string;
  } = $props();

  setContext("flat", true); // see Room
  setContext("round", true);
  const fly = $derived(grow || `cover:${title.name}`);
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

<section class="show" use:inner={{ was: leftAt(), grow: fly }} aria-label={title.name}>
  {#key title.name}
    <Hero page title={title.name} {kind} scene={read ? "read" : "watch"} grow={fly} art={e?.art && url(e.art)} top={kindWord(kind)} note={(film && why(e)) || said.note} ratio={said.ratio} cta={ctaOf(title, prog.map)} off={shut} onplay={() => !shut && onplay(at)} {onback}>
      {#snippet acts()}{#if film && fix}{@render fix(e)}{/if}<button class="btn seen" class:over aria-disabled={over} onclick={() => !over && onhistory()}>{#if over}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>{read ? "Read" : "Watched"}{:else}Mark as {read ? "read" : "watched"}{/if}</button>{/snippet}
      {#snippet foot()}<Score line kind={read ? "read" : "watched"} title={title.name} tag={kind} />{/snippet}
    </Hero>
    {#if film}{@render more?.()}{:else}<EpisodeRows {kind} {items} now={going && !over ? at : -1} wide={wideOf(title.name)} {why} {off} {fix} {onplay} {onmark} />{#if hint}<p>{hint}</p>{/if}{/if}
    <section class="facts" aria-label="About {title.name}">
      <h2 class="media-h">Details</h2>
      <Facts list={factsOf(title, prog.map, long)} />
      {#if tools || kindOf(kind)}<div class="acts">{@render tools?.()}<WatchOn title={title.name} {kind} quiet /></div>{/if}
    </section>
  {/key}
</section>

<style>
  .show :global(.do .btn.seen.over[aria-disabled="true"]) { background: none; border-color: transparent; padding-inline: 8px; cursor: default; } /* it says so, and is no button any more */
  .seen svg { width: 16px; height: 16px; margin-right: 7px; vertical-align: -2px; fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .facts { display: grid; gap: 14px; margin: 8px 0 34px; }
  .facts .media-h { font-size: 23px; }
  .facts :global(dl) { display: flex; flex-wrap: wrap; gap: 8px 40px; }
  .facts :global(dl > div) { display: grid; gap: 0; }
  .facts :global(dl dt) { color: var(--ink); opacity: 0.8; }
  .facts :global(dl dd) { text-align: left; font-size: 18px; }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 18px; }
  .acts :global(.on) { flex: 1 1 420px; }
  /* On the wallpaper the soft words are lost: a ground for the choice, and ink for the line. */
  .facts :global(.seg) { background: var(--glass-solid); }
  .facts :global(:is(.seg button:not([aria-checked="true"]), .line, .line .from)) { color: var(--ink); }
  p { margin: -20px 0 26px; font-size: 15.5px; }
  @media (max-width: 720px) { .facts .media-h { font-size: 20px; } .facts :global(dl) { gap: 8px 28px; } }
</style>
