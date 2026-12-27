<!-- A part that a page folds by itself, with the one move of the app (fold.ts). It is in the page while it is open or still on its way.
     What stands under it and the card around it move along. `show`: the page scrolls until all of it is seen. -->
<script lang="ts">
  import { flushSync, tick, untrack, type Snippet } from "svelte";
  import { fold } from "./fold";

  let { open, id, show = false, children, ...rest }: { open: boolean; id?: string; show?: boolean; class?: string; children: Snippet } = $props();
  // svelte-ignore state_referenced_locally
  let there = $state(open), last = open;
  let el = $state<HTMLElement>();
  $effect(() => { const to = open; untrack(() => turn(to)); });
  async function turn(to: boolean) {
    if (to === last) return;
    last = to;
    if (to && !there) { there = true; await tick(); }
    if (el) fold([el], to, () => { if (!to) flushSync(() => (there = false)); }, { show });
  }
</script>

{#if there}<div class="unfold {rest.class ?? ''}" {id} bind:this={el}>{@render children()}</div>{/if}

<style>
  .unfold { display: flow-root; scroll-margin: calc(var(--top) + 8px) 0 calc(var(--bottom) - 30px); }
</style>
