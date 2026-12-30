<!-- The photos of one group in large. They lie over each other in one size, so an arrow changes only what is different in them. The small
     ones below lead to each. Of doubles the first one stays, of the others he says it. -->
<script lang="ts">
  import { dialog, stands } from "./dialog";
  import { factsSay, type Item } from "./doubles-logic";
  import { fly } from "./fly";
  import { photoPreview, url } from "./library";
  import { whenSays } from "./names";
  import { portal } from "./portal";
  import { swipeView } from "./swipeview";
  import Thumb from "./Thumb.svelte";

  let { items, at, same, label, picOf, tile, onat, onclose, ononly, onall, ondelete }: {
    items: Item[]; at: number; /** the same picture, else he chooses himself */ same: boolean; label: string; picOf: (i: Item) => string; /** where it opens from */ tile: () => HTMLElement | null;
    onat: (n: number) => void; onclose: () => void; /** only the one on show stays */ ononly: () => void; onall: () => void; ondelete: () => void;
  } = $props();

  const SHOWS = /\.(jpe?g|png|webp|gif|bmp|avif)$/i, FILM = /\.(mp4|m4v|mov|webm|mkv|avi|ogv)$/i; // the page shows the first ones as they are
  const item = $derived(items[at]);
  const full = $state<Record<string, string>>({}); // key -> the large picture, once it is read
  /** Reads the one on show, then its neighbours, so an arrow changes the picture in the same frame. */
  $effect(() => {
    let gone = false;
    (async () => {
      for (const i of [item, items[at + 1], items[at - 1]]) {
        if (gone || !i || i.cloud || full[i.key] || FILM.test(i.path)) continue;
        try {
          const src = SHOWS.test(i.path) ? url(i.path) : url((await photoPreview(i.path, i.key, true)).path), pic = new Image();
          pic.src = src;
          await pic.decode();
          full[i.key] = src;
        } catch { /* its small picture stays */ }
      }
    })();
    return () => { gone = true; };
  });
  const ratio = $derived(items[0].w && items[0].h ? items[0].w / items[0].h : 4 / 3);
  const can = (by: number) => at + by >= 0 && at + by < items.length;
  const go = (by: number) => { if (can(by)) onat(at + by); };
  function key(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const act = { ArrowLeft: () => go(-1), ArrowRight: () => go(1), Escape: onclose }[e.key];
    if (!act) return;
    e.preventDefault(); e.stopPropagation(); act();
  }
</script>

<svelte:window onkeydowncapture={key} />

<div class="view twins" use:portal use:stands={false} use:dialog use:swipeView={{ key: item.key, can, go, close: onclose, zoom: true, flies: true }} use:fly={{ key: items[0].key, tile, close: onclose }} role="dialog" aria-modal="true" aria-label={label} data-scheme="dark">
  <button class="shut" aria-label="Close" tabindex="-1" onclick={onclose}></button>
  <div class="pile" data-swipe data-flies style:--r={ratio}>
    {#each items as i, n (i.key)}
      {#if Math.abs(n - at) < 2}<img src={full[i.key] ?? url(picOf(i))} class:on={n === at} alt={n === at ? i.name : ""} aria-hidden={n !== at} draggable="false" />{/if}
    {/each}
  </div>
  {#each [[-1, "The one before", "M10 3.5L5.5 8 10 12.5"], [1, "The next one", "M6 3.5L10.5 8 6 12.5"]] as const as [d, text, line]}
    {#if can(d)}<button class="step" class:next={d > 0} aria-label={text} tabindex="-1" onclick={() => go(d)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={line} /></svg></button>{/if}
  {/each}
  <div class="cap">
    <p role="status"><b>{same ? (at ? "Copy" : "The best one") : `${at + 1} of ${items.length}`}</b> <span>{factsSay(item)}</span> <span>{whenSays(item.mtime)}</span></p>
    <div class="acts">
      <button class="btn sm" onclick={onall}>Keep all</button>
      {#if !same}<button class="btn sm" onclick={ondelete}>Delete</button>{/if}
      <button class="btn pri sm only" onclick={ononly}>{same && !at ? "Clean" : "Keep only this one"}</button>
      <button class="x" aria-label="Close" onclick={onclose}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg></button>
    </div>
  </div>
  <div class="shots" role="group" aria-label="All of them">
    {#each items as i, n (i.key)}<button class:on={n === at} aria-current={n === at} aria-label="Photo {n + 1}{same && !n ? ', the best one' : ''}" onclick={() => onat(n)} {@attach (b) => { if (n === at) b.scrollIntoView({ block: "nearest", inline: "nearest" }); }}><Thumb fill src={picOf(i)} /></button>{/each}
  </div>
</div>

<style>
  /* Dark in both looks: the picture is the only light in the room. */
  .twins { position: fixed; inset: 0; z-index: 50; display: grid; place-items: center; padding: 72px 84px 96px; color: var(--ink); background: rgb(12 6 8 / 0.94); --w: calc(100vw - 168px); --h: calc(100vh - 168px); }
  .shut { position: absolute; inset: 0; cursor: default; }
  .pile { position: relative; z-index: 1; width: min(var(--w), var(--h) * var(--r)); aspect-ratio: var(--r); border-radius: 14px; overflow: hidden; }
  .pile img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; opacity: 0; }
  .pile img.on { opacity: 1; }
  .step { position: absolute; z-index: 2; top: 50%; left: 18px; margin-top: -24px; display: grid; place-items: center; width: 48px; height: 48px; padding: 0; border-radius: 50%; color: #fff; background: rgb(255 255 255 / 0.12); transition: background-color 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .step.next { left: auto; right: 18px; }
  .step:hover { background: rgb(255 255 255 / 0.22); }
  .step:active { transform: scale(0.94); }
  .step svg, .x svg { fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .step svg { width: 18px; }
  .cap { position: absolute; z-index: 2; top: 12px; left: 20px; right: 16px; display: flex; align-items: center; justify-content: space-between; gap: 16px; font-size: 15px; font-variant-numeric: tabular-nums; pointer-events: none; }
  .cap > * { pointer-events: auto; }
  p { min-width: 0; margin: 0; }
  p b { margin-right: 8px; }
  p span { margin-right: 12px; color: var(--ink-soft); }
  .acts { flex: none; display: flex; align-items: center; gap: 8px; }
  .acts .btn { min-height: 40px; padding: 4px 18px; font-size: 14.5px; }
  .only { min-width: 172px; } /* its words change with the picture, its place does not */
  .x { display: grid; place-items: center; width: 44px; height: 44px; padding: 0; border-radius: 50%; color: var(--ink); }
  .x:hover { background: rgb(255 255 255 / 0.14); }
  .x svg { width: 22px; }
  .shots { position: absolute; z-index: 2; bottom: 18px; left: 20px; right: 20px; display: flex; justify-content: safe center; gap: 6px; overflow-x: auto; scrollbar-width: none; padding: 2px; }
  .shots button { flex: none; width: 74px; height: 54px; padding: 0; border-radius: 10px; overflow: hidden; border: 2px solid transparent; opacity: 0.62; transition: opacity 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .shots button.on { opacity: 1; border-color: var(--ink); }
  .shots button:hover { opacity: 1; }
  .shots button:active { transform: scale(0.95); }
  @media (max-width: 720px) {
    .twins { padding: 100px 0 150px; background: rgb(12 6 8); --w: 100vw; --h: calc(100dvh - 250px); }
    .pile { border-radius: 0; }
    .step { display: none; }
    .cap { top: calc(10px + env(safe-area-inset-top)); left: 14px; right: 60px; }
    .acts { position: fixed; left: 8px; right: 8px; bottom: calc(12px + env(safe-area-inset-bottom)); }
    .acts .btn { flex: 1; min-width: 0; min-height: 44px; padding: 4px 8px; }
    .x { position: fixed; top: calc(6px + env(safe-area-inset-top)); right: 6px; }
    .shots { bottom: calc(72px + env(safe-area-inset-bottom)); left: 8px; right: 8px; }
  }
</style>
