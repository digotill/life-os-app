<!-- The wallpaper as it lies behind the pages: the picture, its light, and over them the page's own colour and the dark edges. It is drawn once
     and stands still. The same picture lies over a page where one has to go (Backdrop.svelte). -->
<script lang="ts">
  import { shown, type Shown } from "./wall.svelte";

  const s = $derived(shown());
  // A picture that takes the place of another is empty until the browser has unpacked it, and the wall blinked. So the one before stays
  // under it for a moment. Not while light turns to dark: there both are ready, and the old look must not lie under the new one.
  let last: Shown | undefined, under: Shown | undefined, till = 0, aged = $state(0);
  const layers = $derived.by(() => {
    void aged;
    const now = s, was = last;
    last = now;
    if (!now) return [];
    if (was && was.src !== now.src && document.documentElement.dataset.recolor === undefined) { under = was; till = performance.now() + 700; }
    return under && under.src !== now.src && performance.now() < till ? [under, now] : [now];
  });
  $effect(() => {
    if (layers.length < 2) return;
    const t = setTimeout(() => aged++, 720);
    return () => clearTimeout(t);
  });
</script>

{#if s}
  {#each layers as p (p.src)}
    <div class="pic" style:background-image="url('{p.src}')" style:filter={p.filter || undefined}></div>
    {#if p.glow}<div class="glow" class:hot={p.hot} style:mask-image="url('{p.glow}')" style:opacity={p.shine}></div>{/if}
  {/each}
  <div class="over" style:--veil="{s.veil * 100}%" style:--dark={s.edges}></div>
{/if}

<style>
  div { position: absolute; inset: 0; pointer-events: none; }
  .pic { background: center / cover no-repeat; }
  .glow { background: var(--accent); mask: center / cover no-repeat luminance; }
  .hot { background: oklch(from var(--accent) 0.72 calc(c * 1.5) h); }
  /* Most words with no card under them stand at the top, so in the light a little more of the page's colour falls in there. */
  .over {
    --dim: radial-gradient(ellipse 75% 80% at 50% 45%, transparent 35%, rgb(0 0 0 / var(--dark))), linear-gradient(color-mix(in srgb, var(--bg) var(--veil), transparent) 0 0);
    background: var(--dim);
  }
  :global([data-scheme="light"]) .over { background: linear-gradient(color-mix(in srgb, var(--bg) 52%, transparent) 138px, transparent 230px) 0 0 / 100% 230px no-repeat, var(--dim); }
</style>
