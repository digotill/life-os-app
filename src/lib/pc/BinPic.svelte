<!-- The small picture of a thing in the bin. The icon of its kind stands there from the start, and the picture fades in on it: one that
     Windows cannot make leaves the icon. What is only scrolled past is never asked for. -->
<script lang="ts">
  import BinIcon from "./BinIcon.svelte";
  import { picture } from "$lib/ui/travel";
  import { none, shown, small } from "./bin";
  import { hasPicture, kindOf, type Thing } from "./bin-logic";

  let { thing, secret = false }: { thing: Thing; /** behind the PIN: nothing of it is remembered */ secret?: boolean } = $props();
  // svelte-ignore state_referenced_locally
  const key = thing.key, held = shown.has(key); // a cell is keyed by its thing, so this never changes under it
  let here = $state(false);
  // svelte-ignore state_referenced_locally
  let can = $state(hasPicture(thing) && !none.has(key));
  let gone = false; // scrolled past while it was made: that says nothing about the picture
  $effect(() => () => { gone = true; });
</script>

<span class="pic">
  <BinIcon kind={kindOf(thing)} px={64} bare />
  {#if can}<img {@attach picture(small(thing))} class:in={here} class:held alt="" decoding="async" draggable="false" onload={() => { here = true; if (!secret) shown.add(key); }} onerror={() => { if (gone) return; can = false; if (!secret) none.add(key); }} />{/if}
</span>

<style>
  .pic { position: relative; display: grid; place-items: center; width: 100%; height: 100%; }
  .pic > * { grid-area: 1 / 1; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; opacity: 0; transition: opacity 180ms var(--ease-out); pointer-events: none; }
  img.in { opacity: 1; }
  .held { transition: none; }
</style>
