<!-- What Behind.svelte holds. On its own, so that what is in it finds the part and not the page around it (here.ts). -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { afterSwap } from "$lib/motion";
  import { isPage } from "./here";
  import type { Kept } from "./keep.svelte";

  let { part, on, children }: { part: Kept; on: boolean; children: Snippet } = $props();
  // svelte-ignore state_referenced_locally
  isPage(part);
  const rest = (_: Element) => ({ duration: 1e12 }); // a way out that never ends, as in Kept.svelte
  $effect(() => { if (!on) afterSwap().then(() => { if (!on) for (const a of part.el?.getAnimations() ?? []) a.pause(); }); });
</script>

{#if on}<div bind:this={part.el} out:rest|global>{@render children()}</div>{/if}
