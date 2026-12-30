<!-- The stamp of a trip that was made: the paper scene of its card with the same letters, between the teeth of a stamp and under a postmark.
     The letters rise a little when the button around it (class `art-host`) is touched. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { near } from "$lib/media/near";
  import PopUp from "./PopUp.svelte";
  import type { Trip } from "./life";
  let { t, waits = false }: { t: Trip; /** the scene is built only near the screen: it has a hundred parts, and there can be hundreds of trips */ waits?: boolean } = $props();
  let there = $state(untrack(() => !waits));
</script>

<span class="hold" aria-hidden="true">
  <span class="art stamp">
    <span class="pic">{#if there}<PopUp {t} flat />{:else}<i use:near={() => (there = true)}></i>{/if}</span>
    <svg class="mark" viewBox="0 0 120 60"><circle cx="30" cy="30" r="25" /><circle cx="30" cy="30" r="17" /><path d="M58 14q9-7 18 0t18 0 18 0M60 25q9-7 18 0t18 0 16 0M60 36q9-7 18 0t18 0 16 0M58 47q9-7 18 0t18 0 18 0" /></svg>
  </span>
</span>

<style>
  .hold { display: block; filter: drop-shadow(0 2px 3px rgb(0 0 0 / 0.16)); }
  /* A row of holes along each edge, half in the paper: the middle is whole. */
  .stamp { --hole: 14px; position: relative; padding: 10px; background: var(--art-w); mask: linear-gradient(#000 0 0) content-box, radial-gradient(circle 4px, transparent 94%, #000) calc(var(--hole) / -2) calc(var(--hole) / -2) / var(--hole) var(--hole) round; }
  .pic { display: block; overflow: hidden; border-radius: 3px; }
  .pic > i { display: block; aspect-ratio: 454 / 340; }
  .mark { position: absolute; top: 3%; right: 3%; width: 52%; overflow: visible; fill: none; stroke: var(--art-i); stroke-width: 2.2; stroke-linecap: round; opacity: 0.34; transform: rotate(-9deg); }
</style>
