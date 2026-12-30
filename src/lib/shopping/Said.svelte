<!-- Why Claude did not answer, in one calm line, with the way out beside it: the key, a yes when it was turned off once, or another try. -->
<script lang="ts">
  import { calm, needsKey } from "$lib/claude";
  import { onPhone } from "$lib/phone";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { setPref } from "$lib/prefs.svelte";
  import { OFF } from "./shop-logic";

  let { note, onagain }: { note: string; onagain: () => void } = $props();
  let problem = $state("");
  const yes = () => setPref("shopClaude", true).then(onagain, (e) => (problem = String(e)));
</script>

<div class="said" role="status">
  <p>{note}</p>
  {#if needsKey(note)}<KeyLink problem={note} />
  {:else if note === OFF}{#if !onPhone()}
    <button class="btn sm" onclick={yes}>Let it ask</button>
    <p class="goes">Names, prices, shops, days, your why, what you have, bought or let go, and a picture you paste for it go to Claude. Of your money only one word: easy, tight or over.</p>
    {#if problem}<p role="alert">{problem}</p>{/if}
  {/if}
  {:else if !calm(note)}<button class="btn sm" onclick={onagain}>Try again</button>{/if}
</div>

<style>
  .said { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; }
  p { margin: 0; font-size: 15px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .goes { flex-basis: 100%; font-size: 13px; }
  @media (max-width: 720px) { .said :global(.btn) { min-height: 44px; } }
</style>
