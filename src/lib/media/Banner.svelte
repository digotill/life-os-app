<!-- The top of Watch, Read and Games: the title he is in the middle of, with one button. A wide picture fills it. Without one it is one deep
     colour, that of the poster or of the app, with a cut-paper room at the right (art/scenes) and the poster standing in it. -->
<script lang="ts">
  import { posterOf, wideOf, pickCover } from "./covers.svelte";
  import { tintOf } from "./tints.svelte";
  import Cover from "./Cover.svelte";
  import Art from "$lib/art/Art.svelte";

  let { title, scene, kind = "", art = "", tall = "", plain = false, top = "", note = "", ratio = -1, cta = "", onplay }: {
    title: string; scene: "watch" | "read" | "games"; kind?: string; /** a cover of its own, like Steam's */ tall?: string; /** no title but the page's own name: nothing to look a picture up for */ plain?: boolean; /** a picture of its own, like a video's thumbnail */ art?: string; /** the small line above the name */ top?: string;
    note?: string; /** how far he is, 0 to 1 */ ratio?: number; /** the button; none while the library loads */ cta?: string; onplay?: () => void;
  } = $props();
  const wide = $derived(wideOf(title) || art);
  const poster = $derived(posterOf(title) || tall);
  const tint = $derived(tintOf(title, art));

  let fits = $state(""); // the wide picture that has loaded and is big enough
  let small = $state(""); // or the one that is not: it would look soft over the whole width
  let room = 0, got: HTMLImageElement | undefined; // the banner's width is told after the layout: to ask for it would lay the half built page out
  const loaded = (e: Event) => { got = e.currentTarget as HTMLImageElement; judge(); };
  function judge() {
    if (!got || !room) return;
    if (got.naturalWidth >= room * Math.min(devicePixelRatio, 1.5) * 0.7) fits = wide; else small = wide;
    got = undefined;
  }
  // A picture already decoded (shell/ready.ts) is there from the first frame, with no fade.
  let ready = $state(false);
  const here = (i: HTMLImageElement) => { ready = i.complete && !!i.naturalWidth; if (ready) loaded({ currentTarget: i } as unknown as Event); };
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<section class="banner pane selfglass dyed rise" class:plain data-tell="Where you stopped; press the button to go on." style={tint} bind:borderBoxSize={null, (s: ResizeObserverSize[]) => { room = s?.[0]?.inlineSize ?? 0; judge(); }} aria-label={cta ? `${cta} ${title}` : title} aria-busy={!cta && !note} oncontextmenu={(e) => { e.preventDefault(); if (!plain) pickCover(title, kind, true); }}>
  {#if wide && small !== wide}
    <img {@attach here} class="full" class:in={fits === wide} class:ready src={wide} alt="" draggable="false" decoding="async" onload={loaded} onerror={() => (small = wide)} />
    <div class="shade"></div>
  {/if}
  <div class="who">
    {#if cta || note}
      {#if top}<div class="top">{top}</div>{/if}
      <h2 class:long={title.length > 26}>{title}</h2>
      <p>{note}</p>
      {#if ratio >= 0}<div class="bar"><span style:transform="scaleX({Math.min(1, ratio)})"></span></div>{/if}
      {#if cta}<button class="go" data-opens aria-label="{cta} {title}" onclick={onplay}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.2v9.6L12.6 8z" /></svg>{cta}</button>{/if}
    {/if}
  </div>
  {#if wide ? small === wide : true}
    <!-- svelte-ignore a11y_click_events_have_key_events (the button beside the name does the same) -->
    <div class="beside art-host" class:tap={!!cta} data-scheme="dark" data-opens={cta ? "" : undefined} onclick={onplay}>
      {#if poster || !wide}<div class="room"><Art name="scenes/{scene}" width={600} /></div>{/if}
      {#if poster}<div class="tall"><Cover {title} {kind} art={tall} fill /></div>{:else if wide}<img class="flat" src={wide} alt="" draggable="false" />{/if}
    </div>
  {/if}
</section>

<style>
  /* Its own ground, from the cover's colours or the app's when it has none: dark in both schemes, so white text always reads. */
  .banner {
    overflow-anchor: none; /* its words change in a box that keeps its height: the page must not hold on to them */
    --deep: oklch(from var(--p) 0.27 min(c, 0.085) h); --dye: var(--deep);
    container-type: inline-size; position: relative; display: flex; align-items: stretch; justify-content: space-between; gap: 32px; height: clamp(300px, 36vh, 400px); margin-bottom: 28px; padding: 26px 40px 30px;
    border-radius: 26px; overflow: hidden; isolation: isolate; color: #fff; background: var(--deep); box-shadow: var(--shadow), 0 26px 50px -30px var(--deep);
  }
  .full { position: absolute; inset: 0; z-index: -2; width: 100%; height: 100%; object-fit: cover; object-position: 50% 25%; opacity: 0; transition: opacity 240ms var(--ease-out); pointer-events: none; }
  .full.in { opacity: 1; }
  .full.ready { transition: none; }
  .shade { position: absolute; inset: 0; z-index: -1; pointer-events: none; background: linear-gradient(90deg, color-mix(in oklab, var(--deep) 94%, transparent) 12%, color-mix(in oklab, var(--deep) 74%, transparent) 42%, transparent 78%), linear-gradient(transparent 55%, color-mix(in oklab, var(--deep) 55%, transparent)); }
  .who { flex: 1; min-width: 0; max-width: 620px; display: flex; flex-direction: column; align-items: flex-start; justify-content: flex-end; }
  .top { font-size: 13px; font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: rgb(255 255 255 / 0.86); }
  h2 { margin: 6px 0 8px; font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; font-size: 64px; line-height: 1.12; letter-spacing: -0.01em; text-wrap: balance; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; padding: 0 0.08em 0 0; margin-bottom: 0; } /* the line itself holds the tails of g and y: room below it would show the tops of a third line */
  h2.long { font-size: 46px; }
  p { margin: 4px 0 0; font-size: 17px; color: rgb(255 255 255 / 0.92); font-variant-numeric: tabular-nums; }
  .bar { position: relative; width: min(340px, 100%); height: 5px; margin-top: 12px; border-radius: 99px; overflow: hidden; background: rgb(255 255 255 / 0.28); }
  .bar span { position: absolute; inset: 0; border-radius: inherit; background: #fff; transform-origin: left; }
  .go { display: inline-flex; align-items: center; gap: 9px; min-height: 46px; margin-top: 20px; padding: 8px 26px 8px 20px; border-radius: 999px; font-size: 18px; font-weight: 700; background: #fff; color: var(--deep); box-shadow: 0 10px 24px -12px rgb(0 0 0 / 0.6); transition: transform 140ms var(--ease-out); }
  .go svg { width: 18px; fill: currentColor; }
  .go:active { transform: scale(0.97); }
  .go { --focus: #fff; outline-offset: 3px; }
  @media (hover: hover) and (pointer: fine) { .go:hover { transform: translateY(-1px); } .go:hover:active { transform: scale(0.97); } }
  .beside.tap { cursor: pointer; }
  /* The room stands on the edge of the banner and runs out of it at the right. */
  .beside { flex: none; position: relative; display: flex; align-items: center; justify-content: flex-end; width: clamp(280px, 46%, 600px); margin: -26px -40px -30px 0; }
  .room { position: absolute; inset: 0; }
  .room :global(.art), .room :global(svg) { height: 100%; aspect-ratio: auto; }
  .tall { position: absolute; left: -34px; bottom: 30px; height: 66%; aspect-ratio: 2 / 3; }
  .tall :global(.cover) { box-shadow: 0 22px 44px -18px rgb(0 0 0 / 0.75), 0 0 0 1px rgb(255 255 255 / 0.12); }
  .flat { display: block; width: min(420px, calc(100% - 40px)); margin-right: 40px; aspect-ratio: 16 / 9; object-fit: cover; border-radius: 14px; box-shadow: 0 22px 44px -18px rgb(0 0 0 / 0.75); }
  /* Less room: first the poster goes, then the room, never a word. */
  @container (max-width: 660px) { .tall { display: none; } h2 { font-size: 46px; } h2.long { font-size: 34px; } }
  @container (max-width: 500px) { .banner:not(.plain) .beside { display: none; } }
  @media (max-width: 720px) {
    .banner { height: 250px; margin-bottom: 24px; padding: 20px 22px 22px; }
    h2 { margin: 4px 0 2px; font-size: 46px; }
    h2.long { font-size: 34px; }
    p { margin: 0; font-size: 16px; }
    .go { margin-top: 14px; }
    .plain .who { justify-content: flex-start; }
    .plain .beside { display: block; position: absolute; right: 0; bottom: 0; width: 68%; height: 48%; margin: 0; } /* under the two lines of words */
  }
</style>
