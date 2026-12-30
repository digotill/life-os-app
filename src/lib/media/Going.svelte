<!-- One title he is in the middle of, in "Continue watching": its wide picture with a bar for how far he is. A press goes on. -->
<script lang="ts">
  import { pickCover, posterOf, wantWide, wideOf } from "./covers.svelte";
  import Cover from "./Cover.svelte";
  import Tile from "./Tile.svelte";

  let { title, kind, art = "", note, ratio, onplay, onoff }: { title: string; kind: string; /** a picture of its own, like a video's thumbnail */ art?: string; note: string; /** how far he is, -1 for not known */ ratio: number; onplay: () => void; /** he gave it up */ onoff: () => void } = $props();
  $effect(() => wantWide(title, kind));
  let broken = $state<string[]>([]);
  const src = $derived([wideOf(title), art, posterOf(title)].find((p) => p && !broken.includes(p)));
</script>

<div class="one"><Tile {title} {note} label="Continue {title}" onopen={onplay} onmenu={() => pickCover(title, kind, true)}>
  {#snippet pic()}
    <span class="shot">
      {#if src}<img {src} alt="" loading="lazy" decoding="async" draggable="false" onerror={() => (broken = [...broken, src])} />{:else}<Cover {title} {kind} w={92} />{/if}
      {#if ratio >= 0}<span class="bar"><i style:transform="scaleX({Math.min(1, ratio)})"></i></span>{/if}
    </span>
  {/snippet}
  {#snippet acts()}<button class="btn sm" aria-label="Take off {title}" onclick={onoff}>Take off</button>{/snippet}
</Tile></div>

<style>
  .one { min-width: 0; }
  .one :global(.note) { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; white-space: normal; } /* where he stopped is never cut */
  .one :global(.acts) { bottom: 14px; } /* over the bar */
  .shot { position: relative; display: grid; place-items: center; height: 100%; }
  img { position: absolute; inset: 0; object-position: 50% 30%; }
  .bar { position: absolute; left: 10px; right: 10px; bottom: 10px; height: 5px; border-radius: 9px; overflow: hidden; background: rgb(255 255 255 / 0.4); box-shadow: 0 0 6px rgb(0 0 0 / 0.35); }
  .bar i { display: block; height: 100%; border-radius: inherit; background: #fff; transform-origin: left; }
</style>
