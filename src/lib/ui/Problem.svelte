<!-- What went wrong on a page, in view wherever it is scrolled. `drop` is for typed text that only the page has: it lets go of it. -->
<script lang="ts">
  import { fade } from "svelte/transition";

  let { text, drop }: { text: string; drop?: () => unknown } = $props();
</script>

{#if text}
  <p class="problem float" role="alert" transition:fade={{ duration: 160 }}>
    {text}
    {#if drop}<button class="btn sm" onclick={drop}>{text.includes("Changed on disk") ? "Reload" : "Drop my text"}</button>{/if}
  </p>
{/if}

<style>
  .problem {
    position: sticky; top: calc(var(--top) + 4px); z-index: 5;
    display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px;
    margin: 0 0 14px; padding: 9px 14px; border-radius: 14px;
    color: var(--bad); font-size: 13.5px; overflow-wrap: anywhere;
  }
  :global([aria-modal="true"]) .problem { top: 0; } /* a window has no bar of the app over it: there it would lie on the text */
</style>
