<!-- One thing of the bin, large: a picture or a video to look at, the words of a text, the pages of a PDF, the names in a folder, and
     for all else the facts. Nothing is started and nothing is handed to another app: Rust reads the thing where it lies (pc/bin/look.rs). -->
<script lang="ts">
  import BigPic from "$lib/media/BigPic.svelte";
  import { dialog, stands } from "$lib/media/dialog";
  import { fly } from "$lib/media/fly";
  import { room } from "$lib/pc/activity-logic";
  import { portal } from "$lib/media/portal";
  import { swipeView } from "$lib/media/swipeview";
  import VideoBar from "$lib/media/VideoBar.svelte";
  import { onBack } from "$lib/ui/back";
  import BinIcon from "./BinIcon.svelte";
  import { film, large, page, peek, small } from "./bin";
  import { binOf, formatOf, hasPicture, isFilm, kindOf, many, placeOf, titleOf, whenLong, type Peek, type Thing } from "./bin-logic";

  let { list, at, web, onstep, onback, onclose, back }: {
    list: Thing[]; at: number; /** a paired phone: it has the facts and nothing to look at */ web: boolean;
    onstep: (to: number) => void; onback: (t: Thing) => void; onclose: () => void;
    /** what gets the focus at the end */ back: () => HTMLElement | null | undefined;
  } = $props();

  const t = $derived(list[at]);
  const what = $derived(web || !hasPicture(t) ? "paper" : isFilm(t) ? "film" : "picture");
  const near = $derived(web ? [] : [1, 2, -1].map((d) => list[at + d]).filter((x) => x && hasPicture(x) && !isFilm(x)).map(large));
  const step = (d: number) => { if (list[at + d]) onstep(at + d); };

  // What is in it, for all that is no picture. An answer that comes after another thing was opened is thrown away.
  let inside = $state.raw<Peek>(), failed = $state(""), dead = $state(false), video = $state<HTMLVideoElement>();
  $effect(() => {
    const key = t.key;
    let mine = true;
    inside = undefined; failed = ""; dead = false;
    if (what === "paper" && !web) peek(key).then((p) => { if (mine) inside = p; }, (e) => { if (mine) failed = String(e); });
    return () => { mine = false; };
  });
  $effect(() => onBack(onclose));
  function keys(e: KeyboardEvent) {
    if (e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey || (e.target instanceof HTMLInputElement && e.target.type === "range")) return;
    if (e.key === " " && e.target instanceof HTMLButtonElement && e.target.tabIndex >= 0) return; // Space on a button you tabbed to presses it
    if (e.key === "Escape") onclose();
    else if (e.key === "ArrowRight") step(1);
    else if (e.key === "ArrowLeft") step(-1);
    else if (e.key === " " && video) { if (video.paused) video.play().catch(() => {}); else video.pause(); }
    else return;
    e.preventDefault();
  }
  const facts = $derived([
    ["Kind", formatOf(t)], ["Size", room(t.size)], ["Deleted", whenLong(t.at)], ["It was in", placeOf(t) || "A disk"], ["Now", binOf(t)],
  ].filter(([k]) => !(k === "Size" && !t.size)));
</script>

<svelte:window onkeydown={keys} />

<div class="view" use:portal use:stands={false} use:dialog={back} use:fly={{ key: t.key, tile: () => back()?.querySelector<HTMLElement>(".shot"), close: onclose }} role="dialog" aria-modal="true" aria-label={titleOf(t)} data-scheme="dark">
  <button class="shut" aria-label="Close" tabindex="-1" onclick={onclose}></button>
  <header class="cap">
    <div class="who">
      <h2>{titleOf(t)}</h2>
      {#if what !== "paper"}<p>{formatOf(t)}, {room(t.size)}, deleted {whenLong(t.at)}. It was in {placeOf(t) || "a disk"}. {binOf(t)}.</p>{/if}
    </div>
    <button class="btn pri" onclick={(e) => { if (e.detail < 2) onback(t); }}>Put back</button>
    <button class="x" aria-label="Close" onclick={onclose}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg></button>
  </header>

  {#if what === "paper"}
    <article class="paper scrolls" class:wide={inside?.kind === "pdf" || inside?.kind === "text"}>
      <div class="facts">
        <BinIcon kind={kindOf(t)} px={56} />
        <dl>{#each facts as [k, v] (k)}<div><dt>{k}</dt><dd>{v}</dd></div>{/each}</dl>
      </div>
      {#if failed}<p class="bad" role="alert">It cannot be looked at now. {failed}</p>
      {:else if !web && !inside}<div class="wait" role="status" aria-label="Reading it"><i></i><i></i><i></i></div>
      {:else if inside?.kind === "text"}
        <pre>{inside.text}</pre>
        {#if inside.cut}<p class="note">The file goes on after this.</p>{/if}
      {:else if inside?.kind === "pdf"}
        <div class="pages">{#each { length: inside.pages } as _, n (`${t.key} ${n}`)}<img src={page(t, n)} alt="Page {n + 1} of {inside.pages}" loading={n < 2 ? "eager" : "lazy"} decoding="async" draggable="false" />{/each}</div>
      {:else if inside?.kind === "folder"}
        <h3>{inside.count ? `${many(inside.count, "file")}${inside.more ? " and more" : ""} in it` : inside.shut ? "In it" : "There is no file in it"}</h3>
        <ul>{#each inside.items as i, n (n)}<li><span class="n">{i.name}</span>{#if i.from}<span class="f">{i.from}</span>{/if}<span class="s">{room(i.size)}</span></li>{/each}</ul>
        {#if inside.count > inside.items.length}<p class="note">These are the first {inside.items.length}.</p>{/if}
        {#if inside.shut}<p class="note">{many(inside.shut, "private thing")} in it {inside.shut === 1 ? "has" : "have"} no name here.</p>{/if}
      {:else if inside?.kind === "cloud"}<p class="note">It is only in the cloud, so it cannot be shown here.</p>
      {:else if inside}<p class="note">There is nothing to look at in this kind of file. Life OS starts nothing from the bin.</p>{/if}
    </article>
  {:else}
    <div class="room" use:swipeView={{ key: t.key, can: (d) => !!list[at + d], go: step, close: onclose, zoom: true, flies: true }}>
      <div class="frame" data-swipe>
        {#key t.key}
          {#if what === "film" && !dead}<div class="vid"><BigPic film bind:video src={film(t)} small={small(t)} onfail={() => (dead = true)} /><VideoBar {video} /></div>
          {:else if what === "film"}<BigPic src={small(t)} alt={titleOf(t)} /><p class="cannot" role="status">This kind of video cannot be played here.</p>
          {:else}<BigPic src={large(t)} small={small(t)} light={t.size < 1_500_000} alt={titleOf(t)} {near} />{/if}
        {/key}
      </div>
    </div>
  {/if}

  {#each [[-1, "The one before", "M10 3.5L5.5 8 10 12.5"], [1, "The next one", "M6 3.5L10.5 8 6 12.5"]] as const as [d, text, line] (d)}
    {#if list[at + d]}<button class="step" class:next={d > 0} aria-label={text} onclick={() => step(d)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={line} /></svg></button>{/if}
  {/each}
</div>

<style>
  /* Dark in both looks, as a big photo is: what lies in the bin is the only light in the room. */
  .view { position: fixed; inset: 0; z-index: 50; display: grid; grid-template-rows: auto minmax(0, 1fr); gap: 14px; padding: 14px 84px 24px; color: var(--ink); background: rgb(12 6 8 / 0.965); }
  .shut { position: absolute; inset: 0; cursor: default; }
  .cap { position: relative; z-index: 2; display: flex; align-items: center; gap: 12px; margin: 0 -62px; min-height: 48px; }
  .who { flex: 1; min-width: 0; }
  h2 { margin: 0; font-size: 17px; font-weight: 700; letter-spacing: -0.01em; text-transform: none; color: var(--ink); overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .who p { margin: 2px 0 0; font-size: 13.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; overflow-wrap: anywhere; }
  .cap .btn { flex: none; min-height: 40px; padding-inline: 20px; }
  .x { flex: none; display: grid; place-items: center; width: 44px; height: 44px; padding: 0; border-radius: 50%; transition: background-color 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .x:active, .step:active { transform: scale(0.94); }
  .x svg { width: 22px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .room { position: relative; display: grid; place-items: center; min-height: 0; pointer-events: none; }
  .frame { position: relative; z-index: 1; display: grid; justify-items: center; max-width: 100%; max-height: 100%; min-height: 0; pointer-events: auto; --bp-w: calc(100vw - 168px); --bp-h: calc(100vh - 116px); }
  .frame :global(.bp) { border-radius: 14px; }
  .vid { display: grid; gap: 8px; min-width: min(560px, 80vw); min-height: 0; justify-items: stretch; --bp-h: calc(100vh - 170px); }
  .vid :global(.bp) { justify-self: center; }
  .cannot { margin: 10px 0 0; font-size: 14px; color: var(--ink-soft); }
  .step { position: absolute; z-index: 2; top: 50%; left: 18px; margin-top: -24px; display: grid; place-items: center; width: 48px; height: 48px; padding: 0; border-radius: 50%; color: #fff; background: rgb(255 255 255 / 0.12); transition: background-color 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .step.next { left: auto; right: 18px; }
  .step svg { width: 18px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: rgb(255 255 255 / 0.14); } .step:hover { background: rgb(255 255 255 / 0.22); } }

  .paper { position: relative; z-index: 1; justify-self: center; align-self: center; width: min(560px, 100%); max-height: 100%; overflow: auto; overscroll-behavior: contain; padding: 24px 26px; border-radius: 22px; background: var(--card); border: 1px solid var(--card-line); }
  .paper.wide { width: min(860px, 100%); }
  .facts { display: flex; gap: 20px; align-items: flex-start; }
  dl { flex: 1; min-width: 0; display: grid; gap: 7px; margin: 0; font-size: 14.5px; }
  dl div { display: grid; grid-template-columns: 5.4em minmax(0, 1fr); gap: 12px; }
  dt { color: var(--ink-soft); white-space: nowrap; }
  dd { margin: 0; overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
  .note, .bad { margin: 18px 0 0; font-size: 14px; color: var(--ink-soft); text-wrap: pretty; }
  .bad { color: var(--bad); }
  pre { margin: 20px 0 0; padding: 16px 18px; border-radius: 14px; background: var(--hover); font: 13.5px/1.55 ui-monospace, "Cascadia Mono", Consolas, monospace; white-space: pre-wrap; overflow-wrap: anywhere; tab-size: 4; user-select: text; }
  .pages { display: grid; gap: 14px; margin-top: 20px; }
  .pages img { display: block; width: 100%; min-height: 220px; border-radius: 10px; background: #fff; }
  h3 { margin: 22px 0 6px; font-size: 15px; font-weight: 700; letter-spacing: 0; text-transform: none; color: var(--ink); }
  .paper ul { margin: 0; padding: 0; list-style: none; font-size: 14px; }
  .paper li { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 12px; padding: 7px 0; border-top: 1px solid var(--card-line); }
  .n { flex: 1 1 200px; min-width: 0; overflow-wrap: anywhere; }
  .f { color: var(--ink-soft); overflow-wrap: anywhere; min-width: 0; }
  .s { margin-left: auto; color: var(--ink-soft); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .wait { display: grid; gap: 10px; margin-top: 22px; }
  .wait i { height: 12px; border-radius: 999px; background: var(--hover); }
  .wait i:nth-child(2) { width: 84%; } .wait i:nth-child(3) { width: 60%; }

  /* Phone, and a narrow half: from edge to edge. The arrows stand under the thumb, beside each other. */
  @media (max-width: 720px) {
    .view { gap: 10px; padding: calc(10px + env(safe-area-inset-top)) 12px calc(74px + env(safe-area-inset-bottom)); background: rgb(12 6 8); }
    .cap { margin: 0; gap: 6px 8px; }
    h2 { font-size: 16px; }
    .cap .btn { min-height: 44px; padding-inline: 16px; }
    .frame { --bp-w: 100vw; --bp-h: calc(100dvh - 210px); max-width: none; margin: 0 -12px; }
    .frame :global(.bp) { border-radius: 0; }
    .vid { --bp-h: calc(100dvh - 260px); }
    .paper { align-self: start; padding: 18px 16px; }
    .facts { gap: 14px; }
    .step { top: auto; bottom: calc(14px + env(safe-area-inset-bottom)); left: calc(50% - 56px); margin: 0; }
    .step.next { right: calc(50% - 56px); }
  }
</style>
