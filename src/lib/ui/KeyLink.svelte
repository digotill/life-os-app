<!-- Beside a problem that a key for Claude solves: a button to its field on the page of Jarvis. Beside any other problem it is nothing.
     The key is typed on the laptop alone, so a paired phone says where. -->
<script lang="ts">
  import { needsKey } from "$lib/claude";
  import { onPhone } from "$lib/phone";

  let { problem }: { problem: string } = $props();
</script>

{#if needsKey(problem)}
  {#if onPhone()}<p>On the laptop it goes on the page of Jarvis, under Set up.</p>
  {:else}<a class="btn sm" href="/jarvis#s-key">Put in the key</a>{/if}
{/if}

<style>
  p { margin: 0; font-size: 13px; color: var(--ink-soft); }
  a { width: fit-content; }
  @media (max-width: 720px) { a { min-height: 44px; } }
</style>
