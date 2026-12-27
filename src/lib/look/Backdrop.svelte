<!-- The wallpaper, behind everything. The glass of a card looks at what lies behind it, and it sees nothing as soon as the page it stands in is
     half clear, cut or masked. So over a wallpaper a page never fades and is never cut: the wallpaper itself is laid over it once more.
     - `strips`: at the top, where a scrolled page ends at the foot of the tabs (shell/strips.ts says where).
     - `lid`: over the whole page while it changes (lib/motion.ts moves its opacity). -->
<script lang="ts">
  import { tick } from "svelte";
  import { page } from "$app/state";
  import { afterSwap } from "$lib/motion";
  import { split } from "$lib/shell/split.svelte";
  import { boxOf, windowSize } from "$lib/shell/half-place";
  import { onStrips } from "$lib/shell/strips";
  import type { SceneName } from "$lib/idle/idle-logic";
  import Paint from "./Paint.svelte";
  import { bake, idNow, shown, wall } from "./wall.svelte";
  import { opened } from "$lib/shell/opens.svelte";
  import { schemeIsDark } from "$lib/theme.svelte";
  import { quiet } from "$lib/warm";

  let { over = false }: { /** the ones that lie over the page, in its room */ over?: boolean } = $props();
  const on = $derived(!!shown());
  let ground = $state<HTMLElement>();

  // Everything is live while a slider moves. When it stands for a moment, what is worked out for the picture becomes a part of it. The other
  // one of light and dark is made ready too, so the first change of the look has no work in the middle of its circle.
  $effect(() => {
    if (over || Object.keys(wall.trial).length) return;
    const dark = schemeIsDark(), all = [dark, !dark].map((d) => [d, shown(d)] as const).filter(([, s]) => s && (s.filter || s.glow));
    if (!all.length) return;
    let live = true;
    const t = setTimeout(async () => {
      for (const [d, s] of all) { await opened(); await quiet(); if (live) await bake(s!, d); }
    }, 700);
    return () => { live = false; clearTimeout(t); };
  });

  type Strip = { x: number; y: number; w: number; h: number; z: number; mask: string };
  let strips = $state.raw<Strip[]>([]), size = $state.raw(windowSize());
  /** Where the page ends at its top. A page has a size of its own in a half, so the strip is measured in its px and scaled as it is. */
  function lay() {
    const all: Strip[] = [];
    for (const m of document.querySelectorAll<HTMLElement>(".room main.passed")) {
      // In the window: a page in a half says its own px. `way`: a page that still glides in is laid where it will rest.
      const foot = parseFloat(getComputedStyle(m).getPropertyValue("--foot")), own = m.style.getPropertyValue("--strip"), r = boxOf(m), z = r.width / m.offsetWidth, way = new DOMMatrix(getComputedStyle(m.closest(".stage, .duo")!).transform);
      if (!(foot > 0) || !r.width || m.querySelector(".wash.strips")) continue; // the phone, full screen, and a page with a ground of its own
      const mask = own ? `linear-gradient(#000 0 0), ${own}` : `linear-gradient(#000 ${foot}px, transparent ${foot + 14}px)`;
      all.push({ x: r.left - way.e * z, y: r.top - way.f * z, w: m.offsetWidth, h: own ? 360 : foot + 14, z, mask });
    }
    const now = windowSize();
    if (now.w !== size.w || now.h !== size.h) size = now;
    if (JSON.stringify(all) !== JSON.stringify(strips)) strips = all;
  }
  $effect(() => {
    if (!over || !on) return;
    page.url.href; split.on; split.places; split.held; // each of them moves a page
    let live = true;
    void tick().then(() => live && lay());
    void afterSwap().then(() => live && lay()); // a move that also turns or grows the page
    const off = onStrips(lay);
    window.addEventListener("resize", lay);
    return () => { live = false; off(); window.removeEventListener("resize", lay); };
  });
</script>

{#if on}
  {#if over}
    {#each strips as s, i (i)}
      <div class="strip" class:moves={split.held} aria-hidden="true" style:width="{s.w}px" style:height="{s.h}px" style:transform="translate({s.x}px, {s.y}px) scale({s.z})">
        <div class="cut" style:mask={s.mask} style:mask-composite={s.mask.includes("url(") ? "exclude, add, add, add" : undefined}><div class="all" style:width="{size.w}px" style:height="{size.h}px" style:transform="scale({1 / s.z}) translate({-s.x}px, {-s.y}px)"><Paint /></div></div>
      </div>
    {/each}
    <div class="lid" aria-hidden="true"><Paint /></div>
  {:else}
    <div class="wall" data-wall={idNow()} aria-hidden="true" bind:this={ground}><Paint /></div>
  {/if}
{/if}
{#if wall.scene && !over}{#key wall.scene}{#await import("./Scene.svelte") then { default: Scene }}<Scene name={wall.scene as SceneName} wall={ground} />{/await}{/key}{/if}

<style>
  .wall { position: fixed; z-index: -1; inset: 0; overflow: hidden; isolation: isolate; contain: strict; }
  .lid, .strip { position: fixed; left: 0; top: 0; overflow: hidden; pointer-events: none; contain: strict; }
  .strip { z-index: 1; transform-origin: 0 0; }
  .cut { position: absolute; inset: 0; }
  .all { position: absolute; left: 0; top: 0; transform-origin: 0 0; }
  .moves, .moves .all { will-change: transform; } /* the line between two pages is dragged: the picture in a strip is moved, and not drawn again in each frame. For the same reason its mask stands on a box inside of it */
  .lid { z-index: 8; width: 100%; height: 100%; visibility: hidden; }
</style>
