<!-- The saved preview of a photo, clip or screenshot. Never a video; an empty `src` is the plain box shown until its first preview exists.
     A picture that shows stays until the next one is read and drawn, so a sharper preview comes with no grey in between. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { url } from "./library";
  import { picture } from "$lib/ui/travel";

  // `fill` sizes it to its parent instead of 16:9; `whole` shows all of the picture, letterboxed, instead of cropping it to the box,
  // with nothing behind it; `round` gives that picture the round corners of its tile;
  // `ratio` reports the picture's width / height once it loads, and how wide the preview is.
  let { src, cloud = false, fill = false, whole = false, round = false, ratio }: { src: string; cloud?: boolean; fill?: boolean; whole?: boolean; round?: boolean; ratio?: (r: number, w: number) => void } = $props();
  let broken = $state(""); // a picture that will not load leaves the plain box, never the browser's broken mark
  let now = $state(untrack(() => src));
  let own = $state(0); // width / height, for `round`
  let ready = $state(false); // the first one fades in, unless the browser still has it
  $effect(() => {
    const to = src, had = untrack(() => now);
    if (to === had) return;
    if (!to || !had || untrack(() => broken) === had) { now = to; return; }
    const pic = new Image();
    let gone = false;
    pic.src = url(to);
    pic.decode().then(() => { if (!gone) now = to; }, () => {}); // one that will not load leaves the old one
    return () => { gone = true; };
  });
</script>

<div class="th" class:fill class:whole class:round={round && whole && own > 0} class:clear={whole && ready && !!now && broken !== now} style:--own={round && own ? own : undefined}>
  {#if now && broken !== now}<img {@attach picture(url(now))} {@attach (i) => { if (i.naturalWidth) { ready = true; own = i.naturalWidth / i.naturalHeight; } }} class:in={ready} alt="" decoding="async" draggable="false" onload={(e) => { const i = e.currentTarget as HTMLImageElement; ready = true; own = i.naturalWidth / i.naturalHeight; if (i.isConnected) ratio?.(i.naturalWidth / i.naturalHeight, i.naturalWidth); }} onerror={() => (broken = now)} />{:else if cloud}<span>Online only</span>{/if}
</div>

<style>
  .th { display: grid; place-items: center; font-size: 12px; color: var(--ink-faint); aspect-ratio: 16 / 9; border-radius: 12px; overflow: hidden; background: var(--hover); }
  .fill { grid-template: minmax(0, 1fr) / minmax(0, 1fr); aspect-ratio: auto; width: 100%; height: 100%; border-radius: 0; }
  img { width: 100%; height: 100%; object-fit: cover; display: block; pointer-events: none; opacity: 0; transition: opacity 130ms var(--ease-out); }
  img.in { opacity: 1; }
  .whole img { object-fit: contain; }
  .clear { background: none; }
  .round { container-type: size; }
  .round img { width: min(100cqw, 100cqh * var(--own)); height: auto; aspect-ratio: var(--own); border-radius: var(--tile, 12px); }
</style>
