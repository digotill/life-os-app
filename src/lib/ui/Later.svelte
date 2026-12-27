<!-- A part of a page that lies below the window: <Later><ForYou /></Later>. When the page is opened by a page change it is built
     after the change has ended, in an idle moment, one part after the other, so the page can start to move sooner. In a window
     tall enough to show its place it is there from the first frame. -->
<script module lang="ts">
  import { afterSwap } from "$lib/motion";
  let line: Promise<unknown> = Promise.resolve(); // the parts wait for each other: all at once would hold up one long frame
</script>

<script lang="ts">
  import type { Snippet } from "svelte";
  import { navigating } from "$app/state";

  let { children }: { children: Snippet } = $props();
  const now = !navigating.to; // the page the app opened with
  let on = $state(now);
  if (!now) line = line.then(afterSwap).then(() => (on = true));

  /** Told in the frame that lays the page out, before it is painted: nothing is measured while the page is built. */
  function seen(place: HTMLElement) {
    const ro = new ResizeObserver(() => { ro.disconnect(); if (place.getBoundingClientRect().top < innerHeight) on = true; });
    ro.observe(place);
    return { destroy: () => ro.disconnect() };
  }
</script>

{#if on}{@render children()}{:else}<div use:seen></div>{/if}
