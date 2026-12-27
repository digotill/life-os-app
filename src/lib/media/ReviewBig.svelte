<!-- The large view of the review. K keeps (or replaces, when it is surely the same as his), Delete deletes, the arrows go on: the page has the keys and shows the next one at once. One that
     may be in the library already stands beside that one. The shots of one moment stand in a row on top. -->
<script lang="ts">
  import { fade } from "svelte/transition";
  import BigPic from "./BigPic.svelte";
  import { dialog, stands } from "./dialog";
  import { fly } from "./fly";
  import { portal } from "./portal";
  import { isFilm, momentSays, sizeSays, type Item } from "./review-logic";
  import { small, twinOf, type Old } from "./review.svelte";
  import { photoPreview, url } from "./library";
  import { swipeView } from "./swipeview";
  import Thumb from "./Thumb.svelte";
  import VideoBar from "./VideoBar.svelte";

  let { item, pile, picOf, src, film, near, says, can, go, pick, onclose, tile, back, onkeep, onreplace, ondelete, ononly, oncontextmenu }: {
    item: Item; /** the shots of its moment that are still here, itself too */ pile: Item[]; picOf: (i: Item) => string; src: string; /** the film of a live photo */ film: string; near: string[]; says: string;
    can: (by: number) => boolean; go: (by: number) => void; pick: (rel: string) => void; onclose: () => void; /** where it opens from */ tile: () => HTMLElement | null; /** what gets the focus back */ back: () => HTMLElement | null;
    onkeep: () => void; /** it is better than his and can take its place */ onreplace?: () => void; ondelete: () => void; ononly: () => void; oncontextmenu: (e: MouseEvent) => void;
  } = $props();

  let video = $state<HTMLVideoElement>(), playing = $state(false);
  let old = $state.raw<Old>(), oldFull = $state(""), full = $state.raw<{ rel: string; src: string }>(), failed = $state(""); // each with its picture, so the next one never starts with it
  const SHOWS = /\.(jpe?g|png|webp|gif|bmp|avif)$/i; // the page can show it as it is
  const shows = $derived(SHOWS.test(item.rel));
  const moves = $derived(isFilm(item.rel) || (playing && !!film));
  $effect(() => {
    const { rel, twin } = item;
    let gone = false;
    playing = false; old = undefined; oldFull = ""; failed = "";
    if (twin) twinOf(rel).then((o) => { if (gone) return; old = o; if (!o.cloud && !SHOWS.test(o.path) && !isFilm(o.path)) photoPreview(o.path, o.key, true).then((p) => { if (!gone) oldFull = url(p.path); }, () => {}); }, () => {}); // it went meanwhile: then the new one stands alone
    if (!shows && !isFilm(rel)) small(rel, true).then((p) => { if (!gone) full = { rel, src: url(p.path) }; }, () => { if (!gone) failed = rel; });
    return () => { gone = true; };
  });
  const large = $derived(shows ? src : full?.rel === item.rel ? full.src : "");
  const pic = $derived(picOf(item) && url(picOf(item)));
  const oldPic = $derived(old && !old.cloud && SHOWS.test(old.path) ? url(old.path) : oldFull);
  const which = $derived.by(() => {
    if (!old?.w || !item.w) return "";
    const a = item.w * item.h, b = old.w * old.h;
    return a >= b * 1.5 ? "The new one is larger." : b >= a * 1.5 ? "Yours is larger." : "";
  });
</script>

<div class="view" class:both={!!old} class:pile={pile.length > 1} use:portal use:stands={false} use:dialog={back} use:swipeView={{ key: item.rel, can, go, close: onclose, zoom: true, flies: true }} use:fly={{ key: item.rel, tile, close: onclose }} role="dialog" aria-modal="true" aria-label={momentSays(item)} data-scheme="dark">
  <button class="shut" aria-label="Close" tabindex="-1" onclick={onclose}></button>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="frame" data-swipe {oncontextmenu}>
    <figure>
      {#if moves}
        {#key film + item.rel}<div class="vid"><BigPic film bind:video src={film || src} small={pic} ratio={item.w && item.h ? item.w / item.h : 0} /><VideoBar {video} /></div>{/key}
      {:else if !large && !pic}<div class="wait" role="status"><span>{failed === item.rel ? "This picture could not be shown." : "Making a copy to show"}</span></div>
      {:else}{#key item.rel}<BigPic src={large} small={pic} ratio={item.w && item.h ? item.w / item.h : 0} wide={item.w} alt={momentSays(item)} {near} />{/key}{/if}
      {#if old}<figcaption><b>New</b> <span>{says}</span></figcaption>{/if}
    </figure>
    {#if old}
      <figure in:fade={{ duration: 150 }}>
        {#key old.path}<BigPic src={oldPic || (old.thumb && url(old.thumb))} small={old.thumb && url(old.thumb)} ratio={old.w && old.h ? old.w / old.h : 0} alt="The one in your photos" {near} />{/key}
        <figcaption><b>In your photos</b> <span>{old.cloud ? "Only in the cloud" : sizeSays(old.w, old.h, old.size)}</span></figcaption>
      </figure>
    {/if}
  </div>
  {#each [[-1, "The one before", "M10 3.5L5.5 8 10 12.5"], [1, "The next one", "M6 3.5L10.5 8 6 12.5"]] as const as [d, text, line]}
    {#if can(d)}<button class="step" class:next={d > 0} aria-label={text} tabindex="-1" onclick={() => go(d)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={line} /></svg></button>{/if}
  {/each}
  <div class="cap">
    <span class="ttl"><b>{momentSays(item)}</b> <span>{old ? (item.twin?.sure ? "You have this one, smaller." : `You may have this. ${which}`) : says}</span></span>
    <div class="acts">
      {#if film}<button class="btn sm" aria-pressed={playing} onclick={() => (playing = !playing)}>{playing ? "Show the photo" : "Play"}</button>{/if}
      {#if pile.length > 1}<button class="btn sm" onclick={ononly}>Keep this, delete the rest</button>{/if}
      <button class="btn sm" onclick={ondelete}>Delete</button>
      {#if onreplace}
        <button class="btn sm" class:pri={!item.twin?.sure} onclick={onkeep}>{item.twin?.sure ? "Keep both" : "Keep"}</button>
        <button class="btn sm" class:pri={item.twin?.sure} onclick={onreplace}>Replace mine</button>
      {:else}<button class="btn pri sm" onclick={onkeep}>Keep</button>{/if}
      <button class="x" aria-label="Close" onclick={onclose}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg></button>
    </div>
    {#if pile.length > 1}
      <div class="shots" role="group" aria-label="{pile.length} shots of this moment, the sharpest first">
        {#each pile as p, n (p.rel)}<button class:on={p.rel === item.rel} aria-current={p.rel === item.rel} aria-label="Shot {n + 1}{n ? '' : ', the sharpest'}" onclick={() => pick(p.rel)}><Thumb fill src={picOf(p)} /></button>{/each}
      </div>
    {/if}
  </div>
</div>

<style>
  /* Dark in both looks: the picture is the only light in the room. */
  .view { --top: 72px; position: fixed; inset: 0; z-index: 50; display: grid; place-items: center; padding: var(--top) 84px 24px; color: var(--ink); background: rgb(12 6 8 / 0.94); }
  .view.pile { --top: 138px; }
  .shut { position: absolute; inset: 0; cursor: default; }
  .frame { position: relative; z-index: 1; display: flex; align-items: center; justify-content: center; gap: 24px; max-width: 100%; max-height: 100%; min-height: 0; --bp-w: calc(100vw - 168px); --bp-h: calc(100vh - var(--top) - 24px); }
  .both .frame { --bp-w: calc(50vw - 96px); --bp-h: calc(100vh - var(--top) - 64px); }
  .frame :global(.bp) { border-radius: 14px; }
  figure { display: grid; justify-items: center; gap: 10px; min-width: 0; margin: 0; }
  figcaption { font-size: 14.5px; text-align: center; font-variant-numeric: tabular-nums; }
  figcaption span, .ttl span { color: var(--ink-soft); }
  .vid { display: grid; gap: 8px; min-width: min(560px, var(--bp-w)); --room: calc(var(--bp-h) - 54px); }
  .vid :global(.bp) { justify-self: center; --bp-h: var(--room); }
  .wait { display: grid; place-items: center; width: min(480px, var(--bp-w)); aspect-ratio: 4 / 3; border-radius: 14px; background: var(--hover); }
  .step { position: absolute; z-index: 2; top: 50%; left: 18px; margin-top: -24px; display: grid; place-items: center; width: 48px; height: 48px; padding: 0; border-radius: 50%; color: #fff; background: rgb(255 255 255 / 0.12); transition: background-color 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .step.next { left: auto; right: 18px; }
  .step:hover { background: rgb(255 255 255 / 0.22); }
  .step:active { transform: scale(0.94); }
  .step svg, .x svg { fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .step svg { width: 18px; }
  .cap { position: absolute; z-index: 2; top: 12px; left: 20px; right: 16px; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; font-size: 15px; font-variant-numeric: tabular-nums; pointer-events: none; }
  .cap > * { pointer-events: auto; }
  .ttl { min-width: 0; }
  .ttl b { margin-right: 8px; }
  .acts { display: flex; align-items: center; gap: 8px; }
  .acts .btn { min-height: 40px; padding: 4px 18px; font-size: 14.5px; }
  .x { display: grid; place-items: center; width: 44px; height: 44px; padding: 0; border-radius: 50%; color: var(--ink); }
  .x:hover { background: rgb(255 255 255 / 0.14); }
  .x svg { width: 22px; }
  .shots { flex-basis: 100%; display: flex; justify-content: safe center; gap: 6px; overflow-x: auto; scrollbar-width: none; padding: 2px; }
  .shots button { flex: none; width: 74px; height: 54px; padding: 0; border-radius: 10px; overflow: hidden; border: 2px solid transparent; opacity: 0.62; transition: opacity 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .shots button.on { opacity: 1; border-color: var(--ink); }
  .shots button:hover { opacity: 1; }
  .shots button:active { transform: scale(0.95); }
  @media (max-width: 900px) { .ttl b { display: block; } }
  @media (max-width: 720px) {
    .view { --top: 64px; padding: var(--top) 0 84px; background: rgb(12 6 8); }
    .view.pile { --top: 128px; }
    .step { display: none; }
    .frame { --bp-w: 100vw; --bp-h: calc(100dvh - var(--top) - 92px); }
    .both .frame { flex-direction: column; gap: 10px; --bp-w: 100vw; --bp-h: calc(50dvh - var(--top) / 2 - 84px); }
    .frame :global(.bp) { border-radius: 0; }
    .cap { top: calc(8px + env(safe-area-inset-top)); left: 14px; right: 6px; }
    .cap { padding-right: 48px; }
    .acts { position: fixed; left: 8px; right: 8px; bottom: calc(12px + env(safe-area-inset-bottom)); }
    .acts .btn { flex: 1; min-height: 44px; padding: 4px 8px; }
    .x { position: fixed; top: calc(6px + env(safe-area-inset-top)); right: 6px; }
  }
</style>
