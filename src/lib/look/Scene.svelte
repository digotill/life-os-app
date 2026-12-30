<!-- The slow scene that is tried in Settings > Screensaver, in a card with the shape of the window. Each press shows all of it: first the
     wallpaper in use, as large as the card, then the way the scene comes over it, then the scene. The picture of the scene stands in only when
     it cannot be drawn. It stands still when nobody can see it. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { scenes } from "$lib/idle/scenes";
  import type { SceneName } from "$lib/idle/idle-logic";
  import { idle } from "$lib/idle/away.svelte";
  import { onPhone } from "$lib/phone";
  import { windowSize } from "$lib/shell/half-place";
  import { here, shows } from "$lib/shell/keep.svelte";
  import Paint from "./Paint.svelte";
  import { shown } from "./wall.svelte";

  let { name, label, turn, plays }: { name: SceneName; label: string; /** goes up with each press: it starts again */ turn: number; /** false until its page shows */ plays: boolean } = $props();
  const page = here();
  const TRY = 30 * 60_000; // it is only a try: a page left open does not draw all night
  const ALONE = 900, OVER = 260; // ms: the wallpaper by itself, and how long it takes to lie over the scene before
  let size = $state.raw(windowSize()), wide = $state(0);
  const measure = () => { const now = windowSize(); if (now.w && now.h) size = now; };
  /** The scene before stays under the wallpaper until that has come. */
  const stays = (_: Element) => ({ duration: OVER, css: () => "" });

  function show(el: HTMLCanvasElement) {
    const run = el.parentElement!, paper = run.querySelector<HTMLElement>(".paper")!, born = performance.now();
    const film = scenes(el, {
      pull(transform) { paper.style.transform = transform; }, // the black hole takes the wallpaper with it, as it takes the page
      covered() { paper.style.visibility = "hidden"; },
      plain() { run.classList.add("still"); },
    }, { only: name, box: run, after: ALONE });
    const watch = setInterval(async () => {
      const seen = document.visibilityState === "visible" && !idle.open && performance.now() - born < TRY && (onPhone() || await invoke<boolean>("window_seen").catch(() => true));
      film.still(!seen || idle.open || !shows(page)); // it may have opened, or the page was left, while Windows was asked
    }, 1000);
    const off = $effect.root(() => { $effect(() => { if (idle.open) film.still(true); }); }); // the same scene over the whole window takes all of the drawing
    const back = page?.leaves(() => { film.still(true); return () => film.still(idle.open); }); // behind another page no effect runs, so `plays` cannot end it
    return { destroy() { back?.(); off(); clearInterval(watch); film.stop(); } };
  }
  /** Soft colour, Paper and Plain are the page's own ground and no picture. */
  const ground = (node: HTMLElement) => { if (!shown()) node.style.background = getComputedStyle(document.body).background; };
  const comes = (node: Element) => { node.animate({ opacity: [0, 1] }, { duration: OVER, easing: "ease-out" }); };
</script>

<svelte:window onresize={measure} />

<div class="stand" style:--shape={size.w / size.h}>
  <div class="scene" role="img" aria-label="{label}, as it plays" bind:clientWidth={wide}>
    {#if plays}{#key `${name} ${turn}`}
      <div class="run" use:comes out:stays>
        <div class="mini" style:width="{size.w}px" style:height="{size.h}px" style:transform="scale({wide / size.w})"><div class="paper" use:ground><Paint /></div></div>
        <i style:background-image="url('/wall/scene-{name}.jpg')"></i>
        <canvas use:show></canvas>
      </div>
    {/key}{/if}
  </div>
</div>

<style>
  .stand { grid-area: 2 / 1; min-width: 0; min-height: 0; display: grid; place-items: center; container-type: size; }
  .scene { position: relative; width: min(100cqw, 100cqh * var(--shape)); aspect-ratio: var(--shape); overflow: hidden; border-radius: 22px; background: #000; box-shadow: 0 0 0 1px var(--card-line), var(--shadow, none); }
  .run, i { position: absolute; inset: 0; }
  i { background: center / cover; opacity: 0; transition: opacity 240ms ease-out; }
  .run:global(.still) i { opacity: 1; }
  /* As large as the window and made small as a whole: so it is the wallpaper as it stands, its dark edges and its light too. */
  .mini { position: absolute; background: var(--bg); left: 0; top: 0; transform-origin: 0 0; }
  .paper { position: absolute; inset: 0; }
  canvas { position: absolute; left: 0; top: 0; display: block; }
  @media (max-width: 720px) { .stand { grid-area: auto; height: 46dvh; } }
</style>
