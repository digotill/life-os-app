<!-- The wallpaper, behind everything. The glass of a card looks at what lies behind it, and it sees nothing as soon as the page it stands in is
     half clear, cut or masked. So over a wallpaper a page never fades and is never cut: the wallpaper itself is laid over it once more.
     - `strips`: at the top, where a scrolled page ends at the foot of the tabs (shell/strips.ts says where). A page with a search and buttons
       that stay there has its strip inside, under them: so their glass has the wallpaper behind it, and never what goes by.
     - `lid`: over the whole page while it changes (lib/motion.ts moves its opacity). -->
<script lang="ts">
  import { tick } from "svelte";
  import { page } from "$app/state";
  import { afterSwap, standStill } from "$lib/motion";
  import { split } from "$lib/shell/split.svelte";
  import { boxOf, halfOf, windowSize } from "$lib/shell/half-place";
  import { whole } from "$lib/shell/whole.svelte";
  import { prefs } from "$lib/prefs.svelte";
  import { onStrips, staysIn, veilOf } from "$lib/shell/strips";
  import Paint from "./Paint.svelte";
  import { bake, idNow, shown, wall } from "./wall.svelte";
  import { opened } from "$lib/shell/opens.svelte";
  import { schemeIsDark } from "$lib/theme.svelte";
  import { quiet } from "$lib/warm";

  let { over = false }: { /** the ones that lie over the page, in its room */ over?: boolean } = $props();
  const on = $derived(!!shown());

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

  type Strip = { x: number; y: number; w: number; h: number; z: number; mask: string; foot: number; /** it goes in there */ into?: HTMLElement };
  let cover = $state<HTMLElement>();
  let mains: Element[] = [], veils = $state.raw<number[]>([]);
  /** Over a large picture the strips close slowly, with the scroll. */
  const shade = () => { const now = mains.map(veilOf); if (now.join() !== veils.join()) veils = now; };
  let strips = $state.raw<Strip[]>([]), size = $state.raw(windowSize());
  /** Where the page ends at its top. A page has a size of its own in a half, so the strip is measured in its px and scaled as it is. */
  function lay() {
    const all: Strip[] = [];
    mains = [];
    const passed = document.querySelectorAll<HTMLElement>(".room main.passed");
    if (!passed.length) { if (strips.length) strips = all; if (veils.length) veils = []; return; } // no strip, so nothing is measured: that had the whole new page laid out before it moved
    for (const m of passed) {
      // In the window: a page in a half says its own px. A page that still glides in is measured where it will rest, or its strip stands a
      // little too small and beside its place until the page is idle: a dark band at the top.
      const move = m.closest<HTMLElement>(".stage, .duo")!.style;
      move.setProperty("transform", "none", "important");
      const foot = parseFloat(getComputedStyle(m).getPropertyValue("--foot")), own = m.style.getPropertyValue("--strip-whole"), half = halfOf(m), r = half ? { left: half.x, top: half.y, width: m.offsetWidth * half.z } : boxOf(m), scale = r.width / m.offsetWidth, z = Math.abs(scale - 1) < 0.002 ? 1 : scale; // a half that glides is said to be where it will stand; on a screen at 150% a page can be 1279.7 px wide and say 1280: that is no scale
      move.removeProperty("transform");
      if (!(foot > 0) || !r.width || m.querySelector(".wash.strips")) continue; // the phone, full screen, and a page with a ground of its own
      const into = staysIn(m) ? m : undefined;
      const mask = own ? `linear-gradient(#000 0 0) exclude, ${own}` : `linear-gradient(#000 ${foot}px, transparent ${foot + 14}px)`;
      mains.push(m);
      all.push({ x: r.left, y: r.top, w: half || z !== 1 ? m.offsetWidth : r.width, h: own ? parseFloat(m.style.getPropertyValue("--strip-end")) || 360 : foot + 14, z, mask, foot, into });
    }
    // The same for the window: with the whole px alone the picture in the strip was a hair narrower than the one behind the page.
    const whole = windowSize(), exact = cover?.isConnected ? boxOf(cover) : undefined, now = exact && Math.abs(exact.width - whole.w) < 1 && Math.abs(exact.height - whole.h) < 1 ? { w: exact.width, h: exact.height } : whole;
    if (now.w !== size.w || now.h !== size.h) size = now;
    const same = (a: Strip, b?: Strip) => !!b && (Object.keys(a) as (keyof Strip)[]).every((k) => a[k] === b[k]);
    if (all.length !== strips.length || !all.every((s, i) => same(s, strips[i]))) strips = all;
    shade();
  }
  /** Into the page. It takes itself out again: Svelte takes out what lies between two marks, and this one left them, so an old strip stayed on every
      page that came after, with the size and the place it had on its own. */
  const putIn = (into: HTMLElement) => (e: HTMLElement) => { into.prepend(e); standStill(e.firstElementChild as HTMLElement); return () => e.remove(); };
  $effect(() => {
    if (!over || !on) return;
    page.url.href; split.on; split.places; split.held; whole.on; prefs.menu; // each of them moves a page, or gives it another width
    let live = true;
    void tick().then(() => live && lay());
    void afterSwap().then(() => live && lay()); // a move that also turns or grows the page
    const off = onStrips(lay, shade);
    window.addEventListener("resize", lay);
    return () => { live = false; off(); window.removeEventListener("resize", lay); };
  });
</script>

{#if on}
  {#if over}
    {#snippet cut(s: Strip)}
      <div class="cut" style:mask={s.mask}><div class="all" style:width="{size.w}px" style:height="{size.h}px" style:transform="scale({1 / s.z}) translate({-s.x}px, {-s.y}px)"><Paint /></div></div>
    {/snippet}
    {#each strips as s, i (`${i}${!!s.into}`)}
      {#if s.into}
        <div class="wall-in" class:moves={split.held} aria-hidden="true" data-still {@attach putIn(s.into)}>
          <div style:width="{s.w}px" style:height="{s.h}px" style:opacity={veils[i] ?? 1} style:--foot="{s.foot}px">{@render cut(s)}</div>
        </div>
      {:else}
        <div class="strip" class:moves={split.held} aria-hidden="true" style:width="{s.w}px" style:height="{s.h}px" style:opacity={veils[i] ?? 1} style:--foot="{s.foot}px" style:transform="translate({s.x}px, {s.y}px) scale({s.z})">{@render cut(s)}</div>
      {/if}
    {/each}
    <div class="lid" aria-hidden="true" bind:this={cover}><Paint /></div>
  {:else}
    <div class="wall" data-wall={idNow()} aria-hidden="true"><Paint /></div>
  {/if}
{/if}

<style>
  .wall { position: fixed; z-index: -1; inset: 0; overflow: hidden; isolation: isolate; contain: strict; }
  .lid, .strip { position: fixed; left: 0; top: 0; overflow: hidden; pointer-events: none; contain: strict; }
  .strip { z-index: 1; transform-origin: 0 0; }
  .wall-in { position: sticky; z-index: 3; top: 0; width: 0; height: 0; pointer-events: none; }
  .wall-in > div { position: absolute; left: 0; top: 0; overflow: hidden; contain: strict; }
  .cut { position: absolute; inset: 0; background: var(--bg); } /* seen nowhere: the picture is scaled in here, and its first line at the top of the window is a little clear */
  .all { position: absolute; left: 0; top: 0; transform-origin: 0 0; }
  .moves, .moves .all { will-change: transform; } /* the line between two pages is dragged: the picture in a strip is moved, and not drawn again in each frame. For the same reason its mask stands on a box inside of it */
  .lid { z-index: 8; width: 100%; height: 100%; visibility: hidden; }
</style>
