<!-- Why Claude did not answer, in one calm line, with the way out beside it: the key, the switch, or another try. -->
<script lang="ts">
  import { calm, needsKey } from "$lib/claude";
  import { onPhone } from "$lib/phone";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { OFF } from "./shop-logic";

  let { note, onagain }: { note: string; onagain: () => void } = $props();
</script>

<div class="said" role="status">
  <p>{note}</p>
  {#if needsKey(note)}<KeyLink problem={note} />
  {:else if note === OFF}{#if !onPhone()}<a class="btn sm" href="/jarvis#s-shopping">Show the switch</a>{/if}
  {:else if !calm(note)}<button class="btn sm" onclick={onagain}>Try again</button>{/if}
</div>

<style>
  .said { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; }
  p { margin: 0; font-size: 15px; color: var(--ink-soft); overflow-wrap: anywhere; }
  a { width: fit-content; }
  @media (max-width: 720px) { .said :global(.btn) { min-height: 44px; } }
</style>
