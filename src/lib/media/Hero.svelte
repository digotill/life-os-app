<!-- The large picture on top of Watch, Read and the page of every title. It begins at the edge of the window, under the tabs, and melts into the
     wallpaper at its foot. The words stand on it, with one main button. Without a wide picture the cover is the light of the room: blurred
     behind, and crisp beside the words. A cover stands there too on Read, where it is the book, and on the page of a title, where it flies in. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import Art from "$lib/art/Art.svelte";
  import { blurbOf, wantBlurb } from "./blurb.svelte";
  import { bleeds } from "$lib/shell/strips";
  import { stoodOpen } from "./case";
  import Cover from "./Cover.svelte";
  import { pickCover, posterOf, wantWide, wideOf } from "./covers.svelte";
  import { tintOf } from "./tints.svelte";

  let { title, scene, kind = "", art = "", poster = "", plain = false, page = false, top = "", note = "", ratio = -1, cta = "", onplay, onpage, onoff, onback, acts, foot, off = false, grow }: {
    title: string; scene: "watch" | "read"; kind?: string; /** a picture of its own, like a video's thumbnail */ art?: string; /** its cover, until it has a saved one */ poster?: string; /** no title but the page's own name: nothing to look a picture up for */ plain?: boolean;
    /** the page of one title: nothing stands over it but the tabs, and Back */ page?: boolean; /** the small line above the name */ top?: string; note?: string; /** how far he is, 0 to 1 */ ratio?: number;
    /** the main button; none while the library loads */ cta?: string; onplay?: () => void; onpage?: () => void; /** takes it off what he goes on with */ onoff?: () => void; onback?: () => void; /** more beside the button */ acts?: Snippet; /** a line under the buttons */ foot?: Snippet; /** the button cannot be pressed */ off?: boolean; /** see Cover */ grow?: string;
  } = $props();

  $effect(() => { if (!plain) { wantWide(title, kind); wantBlurb(title, kind); } });
  // The widest one that loads and is not too small for the whole width. Else the light of the cover.
  let bad = $state<string[]>([]);
  const wide = $derived([wideOf(title), art].find((p) => p && !bad.includes(p)) ?? "");
  const light = $derived(posterOf(title) || wideOf(title) || art || poster);
  const book = $derived(!plain && !!kind && (!!grow || scene === "read" || !wide));
  const tint = $derived(tintOf(title, art));
  let ready = $state("");
  const judge = (i: HTMLImageElement, src: string) => { if (i.naturalWidth < 900) bad = [...bad, src]; else ready = src; };
  const here = (src: string) => (i: HTMLImageElement) => { if (i.complete && i.naturalWidth) judge(i, src); }; // decoded already: there from the first frame

  const about = $derived(plain ? undefined : blurbOf(title, kind));
  // svelte-ignore state_referenced_locally
  const held = !plain && !!kind && !about; // the words may still come: their room is there, so nothing moves
  const facts = $derived([top, about?.year, ...(about?.genres ?? [])].filter(Boolean).join(" · "));
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<section class="hero" class:plain class:page class:book style={tint} use:bleeds aria-label={cta ? `${cta} ${title}` : title} aria-busy={!cta && !note && !page} oncontextmenu={(e) => { e.preventDefault(); if (!plain) pickCover(title, kind, true); }}>
  <div class="scene" aria-hidden="true">
    {#if wide}<img class="wide" class:in={ready === wide} src={wide} alt="" draggable="false" decoding="async" {@attach here(wide)} onload={(e) => judge(e.currentTarget as HTMLImageElement, wide)} onerror={() => (bad = [...bad, wide])} />
    {:else if light}<img class="light" src={light} alt="" draggable="false" decoding="async" />{/if}
    {#if plain}<div class="room art-host" data-scheme="dark"><Art name="scenes/{scene}" width={600} /></div>{/if}
    <i class="shade"></i>
  </div>
  {#if onback}<button class="btn back" onclick={onback}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>{/if}
  {#if cta || note || page}
    {#if book}<div class="tall" data-grow={grow} {@attach (box) => { if (grow) stoodOpen(box); }}><Cover {title} {kind} art={poster} fill /></div>{/if}
    <div class="who" data-scheme="dark" data-line>
      {#if facts}<p class="top">{facts}</p>{/if}
      <h2 class:long={title.length > 16} class:longer={title.length > 34}>{title}</h2>
      {#if about?.text || held}<p class="about" class:held>{about?.text}</p>{/if}
      {#if note}<p class="note" role={plain && acts ? "alert" : undefined}>{note}</p>{/if}
      {#if ratio >= 0}<div class="bar"><span style:transform="scaleX({Math.min(1, ratio)})"></span></div>{/if}
      {#if cta}<div class="do">
        <button class="btn go" data-opens aria-label="{cta} {title}" disabled={off} onclick={onplay}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.2v9.6L12.6 8z" /></svg>{cta}</button>
        {#if onpage}<button class="btn" data-page aria-label="Open the page of {title}" onclick={onpage}>More</button>{/if}
        {#if onoff}<button class="btn" aria-label="Take off {title}" onclick={onoff}>Take off</button>{/if}
        {@render acts?.()}
      </div>{:else if acts}<div class="do">{@render acts()}</div>{/if}
      {@render foot?.()}
    </div>
  {/if}
</section>

<style>
  /* --over: what the shell and the line of the page put above it. The picture goes up to the edge of the window behind them. */
  .hero {
    --over: calc(var(--top) + 58px); --tall: clamp(400px, 60vh, 700px);
    position: relative; display: flex; align-items: flex-end; gap: 30px; min-height: calc(var(--tall) - var(--over)); margin-bottom: 44px; padding: 24px 0 14px; overflow-anchor: none;
  }
  .page { --over: var(--top); --tall: clamp(460px, 68vh, 780px); }
  @media (min-width: 1284px) { :global(.shell.side .stage:not(.duo)) .hero { --over: var(--top); } }
  :global(.shell.whole) .hero { --over: var(--top); }
  /* The ground is dark in both schemes, so white words always read. Its foot and its side are a mask: what lies behind goes on without an edge. */
  .scene {
    --deep: oklch(from var(--p) 0.24 min(c, 0.07) h);
    position: absolute; z-index: -1; inset: calc(-1 * var(--over)) -24px -74px; overflow: hidden; pointer-events: none; background: linear-gradient(90deg, var(--deep), oklch(from var(--p) 0.34 min(c, 0.09) h));
    mask: linear-gradient(#000 calc(100% - 210px), rgb(0 0 0 / 0.86) calc(100% - 130px), rgb(0 0 0 / 0.3) calc(100% - 56px), transparent) intersect, linear-gradient(90deg, transparent, #000 34px);
  }
  /* On a light wallpaper the words need the whole picture behind them, so it goes on under the buttons and ends sooner. */
  :global(html[data-scheme="light"]) .scene { mask: linear-gradient(#000 calc(100% - 92px), rgb(0 0 0 / 0.82) calc(100% - 72px), rgb(0 0 0 / 0.42) calc(100% - 46px), rgb(0 0 0 / 0.1) calc(100% - 18px), transparent) intersect, linear-gradient(90deg, transparent, #000 34px); }
  /* What the frame draws over the picture: not see-through there, so its words read on any picture. */
  :global(.stays:has(+ .hero) .btn:not(.pri)), :global(html[data-holds~="hero"] .shell :is(.subs, .winbar .controls, .shell:not(.side) .chrome > .top)) { background: var(--glass-solid); }
  .scene > * { position: absolute; inset: 0; width: 100%; height: 100%; }
  .wide { object-fit: cover; object-position: 50% 28%; opacity: 0; transition: opacity 320ms var(--ease-out); }
  .wide.in { opacity: 1; }
  .scene > .light { inset: -12%; width: 124%; height: 124%; object-fit: cover; filter: blur(52px) saturate(1.25); opacity: 0.85; }
  .shade { background: linear-gradient(90deg, rgb(8 5 7 / 0.84), rgb(8 5 7 / 0.62) 32%, rgb(8 5 7 / 0.12) 64%, transparent 82%), linear-gradient(transparent 52%, rgb(8 5 7 / 0.5)), linear-gradient(rgb(8 5 7 / 0.42), transparent 130px); }
  .book .shade { background: linear-gradient(90deg, rgb(8 5 7 / 0.84), rgb(8 5 7 / 0.66) 48%, rgb(8 5 7 / 0.14) 76%, transparent 90%), linear-gradient(transparent 52%, rgb(8 5 7 / 0.5)), linear-gradient(rgb(8 5 7 / 0.42), transparent 130px); }
  .scene > .room { inset: auto 28px 50px auto; width: min(44%, 640px); height: auto; }

  .who { position: relative; min-width: 0; width: min(680px, 100%); color: var(--ink); text-shadow: none; animation: rise 380ms var(--ease-out) backwards; }
  p { margin: 0; }
  .top { font-size: 16px; font-weight: 700; color: var(--gold); }
  h2 { margin: 2px 0 8px; font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; font-size: 84px; line-height: 1.04; letter-spacing: -0.015em; color: #fff; text-wrap: balance; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; padding: 0 0.08em 0.04em 0; }
  h2.long { font-size: 62px; }
  h2.longer { font-size: 44px; }
  .about { max-width: 60ch; margin-bottom: 12px; font-size: 17px; line-height: 1.45; color: rgb(255 255 255 / 0.88); text-wrap: pretty; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; overflow: hidden; }
  .page .about { -webkit-line-clamp: 5; line-clamp: 5; }
  .about.held { min-height: 3lh; }
  .note { font-size: 17px; font-weight: 600; color: #fff; font-variant-numeric: tabular-nums; }
  .bar { position: relative; width: min(340px, 100%); height: 5px; margin-top: 10px; border-radius: 99px; overflow: hidden; background: rgb(255 255 255 / 0.3); }
  .bar span { position: absolute; inset: 0; border-radius: inherit; background: var(--accent); transform-origin: left; }
  .do { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin-top: 18px; }
  .do :global(.btn) { min-height: 48px; padding-inline: 22px; font-size: 16.5px; color: #fff; background: rgb(255 255 255 / 0.16); border: 1px solid rgb(255 255 255 / 0.2); box-shadow: none; }
  .do .go { padding: 8px 32px 8px 24px; font-size: 19px; font-weight: 700; background: #fff; color: #17090d; border-color: #fff; }
  .do .go:disabled { opacity: 0.5; }
  .do .go svg { width: 19px; height: 19px; fill: currentColor; stroke: none; }
  @media (hover: hover) and (pointer: fine) { .do :global(.btn:not(.go):enabled:hover) { background: rgb(255 255 255 / 0.27); } .do .go:enabled:hover { background: rgb(255 255 255 / 0.86); } }
  .back { position: absolute; z-index: 1; top: 0; left: 0; min-height: 40px; background: var(--glass-solid); }
  .tall { position: relative; flex: none; width: clamp(150px, 15vw, 230px); aspect-ratio: 2 / 3; }
  .tall :global(.cover) { box-shadow: 0 26px 50px -18px rgb(0 0 0 / 0.8), 0 0 0 1px rgb(255 255 255 / 0.12); }
  .page.book { padding-top: 60px; }

  /* The picture goes on behind the search and the tabs, the words and the cover end softly at their foot. It follows the scroll by itself. */
  @property --gone { syntax: "<length-percentage>"; inherits: false; initial-value: -40px; }
  @keyframes gone { from { --gone: -40px; } to { --gone: calc(100% - 80px); } } /* 80 px: the mask is so much larger, for the shadow of the cover and the ring of a key */
  @media (min-width: 721px) {
    :global(.shell:not(.whole)) .hero > :is(.who, .tall, .back) {
      mask: linear-gradient(transparent var(--gone), #000 calc(var(--gone) + 40px)) -80px 0 / calc(100% + 160px) calc(100% + 80px) no-repeat no-clip;
      animation: gone linear both; animation-timeline: view(block calc(var(--over) - 14px) 0px); animation-range: exit -40px exit 100%;
    }
    :global(.shell:not(.whole)) .hero > .who { animation: gone linear both, rise 380ms var(--ease-out) backwards; animation-timeline: view(block calc(var(--over) - 14px) 0px), auto; animation-range: exit -40px exit 100%, normal; }
  }

  :global(html[data-nav]) .hero > .who { animation-duration: auto, 0.01ms; }

  @media (max-width: 1100px) { h2 { font-size: 62px; } h2.long { font-size: 46px; } h2.longer { font-size: 34px; } }
  @media (max-width: 720px) {
    .hero, .page { --tall: 480px; flex-wrap: wrap; gap: 14px; margin-bottom: 18px; padding-bottom: 6px; }
    .scene, :global(html[data-scheme="light"]) .scene { inset-inline: -14px; mask: linear-gradient(#000 calc(100% - 180px), rgb(0 0 0 / 0.8) calc(100% - 100px), transparent); }
    .shade, .book .shade { background: linear-gradient(transparent 14%, rgb(8 5 7 / 0.8) 72%), linear-gradient(rgb(8 5 7 / 0.42), transparent 130px); }
    .tall { width: 112px; }
    .who { width: 100%; }
    h2 { font-size: 46px; } h2.long { font-size: 36px; } h2.longer { font-size: 28px; }
    .top { font-size: 14.5px; }
    .about { font-size: 15.5px; }
    .note { font-size: 15.5px; }
    .do { margin-top: 14px; }
    .do .go { flex: 1 1 auto; }
    .back { min-height: 44px; }
    .page.book { padding-top: 64px; }
    .scene > .room { width: 100%; opacity: 0.5; }
  }
  @media (max-width: 720px) and (max-height: 740px) { .tall { width: 84px; } .page .about { -webkit-line-clamp: 3; line-clamp: 3; } } /* the main button stays above the bars */
</style>
