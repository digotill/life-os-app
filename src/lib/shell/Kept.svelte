<!-- One page of the window (keep.svelte.ts). While another one shows, it stands in a way out that never ends: Svelte keeps all of its
     state and runs nothing of it, and when the page is back the way out is taken back. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { afterSwap } from "$lib/motion";
  import { isPage } from "./here";
  import type { Kept } from "./keep.svelte";
  import Own from "./Own.svelte";

  let { page, on, children }: { page: Kept; on: boolean; children: Snippet } = $props();
  // svelte-ignore state_referenced_locally
  isPage(page);
  // Asked each time it is left: a page that is dropped goes at once. The other number is 31 years.
  const rest = (_: Element) => () => ({ duration: page.gone ? 0 : 1e12 });
  /** A page of the second half goes there before a part of it is measured. */
  const into = (node: HTMLElement) => { page.into?.append(node.parentElement!); };
  // The way out is an animation of nothing. It stands still, or the browser would count its frames. After the change: to ask for it has
  // the browser work out the page that comes.
  $effect(() => { if (!on) afterSwap().then(() => { if (!page.on) for (const a of page.el?.getAnimations() ?? []) a.pause(); }); });
</script>

{#if on}
  <div class="page" class:broad={/^\/(media|games)/.test(page.id)} bind:this={page.el} out:rest|global>{#if page.into}<i hidden use:into></i>{/if}{#if page.own}<Own of={page.own} />{:else}{@render children()}{/if}</div>
{/if}

<style>
  .page { padding: var(--top) 32px var(--bottom); max-width: 1320px; margin: 0 auto; }
  .broad { max-width: 1800px; padding-inline: 24px; } /* a wall of pictures takes the room there is */
  @media (max-width: 720px) {
    .page { padding-left: max(14px, env(safe-area-inset-left, 0px)); padding-right: max(14px, env(safe-area-inset-right, 0px)); }
  }
</style>
