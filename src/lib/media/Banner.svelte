<!-- The picture on top of every page of Media, and of the page of one title. The words stand on a pane of glass in its corner, with one main button.
     Without a wide picture it is one deep colour, that of the poster or of the app, with a cut-paper room at the right (art/scenes) and the poster in it. -->
<script module lang="ts">
  /** What the top of a page shows of a title. */
  export type Stage = { title: string; kind: string; /** a picture of its own, like a video's thumbnail */ art?: string; /** a cover of its own, like Steam's */ tall?: string; /** the small line above the name: Film, Series, Game */ top: string; note: string; /** how far he is, 0 to 1 */ ratio?: number; cta: string; onplay: () => void; /** opens the page of the title */ onpage?: () => void; /** takes it off what he goes on with */ onoff?: () => void };
</script>

<script lang="ts">
  import type { Snippet } from "svelte";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import { posterOf, wantWide, wideOf, pickCover } from "./covers.svelte";
  import { tintOf } from "./tints.svelte";
  import Cover from "./Cover.svelte";
  import { stoodOpen } from "./case";
  import Art from "$lib/art/Art.svelte";

  let { title, scene, kind = "", art = "", tall = "", plain = false, top = "", note = "", ratio = -1, cta = "", onplay, onpage, onback, acts, off = false, grow }: {
    title: string; scene: "watch" | "read" | "games"; kind?: string; /** a cover of its own, like Steam's */ tall?: string; /** no title but the page's own name: nothing to look a picture up for */ plain?: boolean; /** a picture of its own, like a video's thumbnail */ art?: string; /** the small line above the name */ top?: string;
    note?: string; /** how far he is, 0 to 1 */ ratio?: number; /** the button; none while the library loads */ cta?: string; onplay?: () => void; onpage?: () => void; /** it is the page of one title: Back stands in its corner */ onback?: () => void; /** more beside the button */ acts?: Snippet; /** the button cannot be pressed */ off?: boolean; /** see Cover: on the page of a title its poster flies here out of the shelf and stands open */ grow?: string;
  } = $props();
  const kept = $derived(wideOf(title));
  $effect(() => { if (!plain) wantWide(title, kind); });
  let soft = $state(""); // the kept one is too small for this width: `art` takes its place, such as Steam's wide picture
  const wide = $derived((kept !== soft && kept) || art || kept);
  const poster = $derived(posterOf(title) || tall);
  const tint = $derived(tintOf(title, art));

  let fits = $state(""); // the wide picture that has loaded and is big enough
  let small = $state(""); // or the one that is not: it would look soft over the whole width
  let room = 0, got: HTMLImageElement | undefined; // the banner's width is told after the layout: to ask for it would lay the half built page out
  const loaded = (e: Event) => { got = e.currentTarget as HTMLImageElement; judge(); };
  function judge() {
    if (!got || !room) return;
    if (got.naturalWidth >= room * Math.min(devicePixelRatio, 1.5) * 0.6) fits = wide; else if (art && wide === kept) soft = kept; else small = wide;
    got = undefined;
  }
  // A picture already decoded (shell/ready.ts) is there from the first frame, with no fade.
  let ready = $state(false);
  const here = (i: HTMLImageElement) => { ready = i.complete && !!i.naturalWidth; if (ready) loaded({ currentTarget: i } as unknown as Event); };
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<section class="banner pane selfglass dyed rise" class:plain style={tint} bind:borderBoxSize={null, (s: ResizeObserverSize[]) => { room = s?.[0]?.inlineSize ?? 0; judge(); }} aria-label={cta ? `${cta} ${title}` : title} aria-busy={!cta && !note} oncontextmenu={(e) => { e.preventDefault(); if (!plain) pickCover(title, kind, true); }}>
  {#if wide && small !== wide}
    <img {@attach here} class="full" class:in={fits === wide} class:ready src={wide} alt="" draggable="false" decoding="async" onload={loaded} onerror={() => { if (art && wide === kept) soft = kept; else small = wide; }} />
  {/if}
  <div class="who onpic" class:none={!cta && !note}>
    {#if cta || note}
      {#if top}<div class="top"><TabIcon of={scene === "games" ? "/games" : `/media/${scene}`} />{top}</div>{/if}
      <h2 class:long={title.length > 14} class:longer={title.length > 30}>{title}</h2>
      <p>{note}</p>
      {#if ratio >= 0}<div class="bar"><span style:transform="scaleX({Math.min(1, ratio)})"></span></div>{/if}
      {#if cta}<div class="do">
        <button class="btn pri go" data-opens aria-label="{cta} {title}" disabled={off} onclick={onplay}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.2v9.6L12.6 8z" /></svg>{cta}</button>
        {#if onpage}<button class="btn" data-page aria-label="Open the page of {title}" onclick={onpage}>Open page</button>{/if}
        {@render acts?.()}
      </div>{/if}
    {/if}
  </div>
  {#if onback}<button class="btn back onpic" onclick={onback}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>{/if}
  {#if wide ? small === wide : true}
    <!-- svelte-ignore a11y_click_events_have_key_events (the button beside the name does the same) -->
    <div class="beside art-host" class:tap={!!cta} data-scheme="dark" data-opens={cta ? "" : undefined} onclick={onplay}>
      {#if poster || !wide}<div class="room"><Art name="scenes/{scene}" width={600} /></div>{/if}
      {#if poster}<div class="tall" data-grow={grow} {@attach (box) => { if (grow) stoodOpen(box); }}><Cover {title} {kind} art={tall} fill /></div>{:else if wide}<img class="flat" src={wide} alt="" draggable="false" />{/if}
    </div>
  {/if}
</section>

<style>
  /* Its own ground, from the cover's colours or the app's when it has none: dark in both schemes, so white text always reads. */
  .banner {
    overflow-anchor: none; /* its words change in a box that keeps its height: the page must not hold on to them */
    --deep: oklch(from var(--p) 0.27 min(c, 0.085) h); --dye: var(--deep);
    container-type: inline-size; position: relative; height: clamp(340px, 42vh, 430px); margin-bottom: 16px;
    border-radius: 26px; overflow: hidden; isolation: isolate; background: var(--deep); box-shadow: var(--shadow);
  }
  .full { position: absolute; inset: 0; z-index: -2; width: 100%; height: 100%; object-fit: cover; object-position: 50% 35%; opacity: 0; transition: opacity 240ms var(--ease-out); pointer-events: none; }
  .full.in { opacity: 1; }
  .full.ready { transition: none; }
  /* The words never stand on the picture itself: the pane is the glass of the app, in its own light or dark. */
  .who { position: absolute; z-index: 1; left: 20px; bottom: 20px; width: min(500px, 100% - 40px); padding: 18px 24px 22px; border-radius: 22px; color: var(--ink); box-shadow: var(--shadow), var(--glass-shine); }
  .who.none { display: none; }
  .top { display: flex; align-items: center; gap: 8px; font-size: 15px; font-weight: 700; color: var(--gold); }
  h2 { margin: 2px 0 4px; font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; font-size: 62px; line-height: 1.12; letter-spacing: -0.01em; text-wrap: balance; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; padding: 0 0.08em 0 0; } /* the line itself holds the tails of g and y: room below it would show the tops of a third line */
  h2.long { font-size: 44px; }
  h2.longer { font-size: 32px; }
  p { margin: 0; font-size: 17px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .bar { position: relative; height: 5px; margin-top: 12px; border-radius: 99px; overflow: hidden; background: color-mix(in srgb, var(--ink) 20%, transparent); }
  .bar span { position: absolute; inset: 0; border-radius: inherit; background: var(--accent); transform-origin: left; }
  .do { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 16px; }
  .do :global(.btn) { min-height: 48px; padding-inline: 20px; font-size: 16px; }
  .do .go { padding: 8px 28px 8px 22px; font-size: 19px; font-weight: 700; }
  .do .go svg { width: 18px; height: 18px; fill: currentColor; stroke: none; }
  .back { position: absolute; z-index: 1; top: 18px; left: 20px; min-height: 40px; color: var(--ink); }
  .beside.tap { cursor: pointer; }
  /* The room stands on the edge of the banner and runs out of it at the right. */
  .beside { position: absolute; inset: 0 0 0 auto; display: flex; align-items: center; justify-content: flex-end; width: min(46%, 640px, 100% - 548px); }
  .room { position: absolute; inset: 0; }
  .room :global(.art), .room :global(svg) { height: 100%; aspect-ratio: auto; }
  .tall { position: absolute; left: -34px; bottom: 30px; height: 66%; aspect-ratio: 2 / 3; }
  .tall :global(.cover) { box-shadow: 0 22px 44px -18px rgb(0 0 0 / 0.75), 0 0 0 1px rgb(255 255 255 / 0.12); }
  .flat { display: block; width: min(420px, calc(100% - 40px)); margin-right: 40px; aspect-ratio: 16 / 9; object-fit: cover; border-radius: 14px; box-shadow: 0 22px 44px -18px rgb(0 0 0 / 0.75); }
  /* Less room: first the poster goes, then the room, never a word. */
  @container (max-width: 1020px) { .tall { display: none; } }
  @container (max-width: 860px) { .banner:not(.plain) .beside { display: none; } }
  @container (max-width: 1020px) { .plain .who { width: min(500px, 56%); } .plain .beside { width: 38%; } }
  @container (max-width: 560px) { h2 { font-size: 46px; } h2.long { font-size: 34px; } h2.longer { font-size: 26px; } }
  @media (max-width: 720px) {
    .banner { height: 330px; margin-bottom: 12px; border-radius: 22px; }
    .who { left: 10px; bottom: 10px; width: calc(100% - 20px); padding: 12px 16px 16px; border-radius: 16px; }
    p { font-size: 16px; }
    .do { margin-top: 12px; }
    .back { top: 10px; left: 10px; min-height: 44px; }
    .plain { height: 260px; }
    .plain .who { width: calc(100% - 20px); }
    .plain .beside { width: 100%; }
  }
</style>
