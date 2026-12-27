<!-- What went wrong with the lists of a page, in view wherever it is scrolled, and the typed words that no file took. -->
<script lang="ts" generics="T">
  import { fade } from "svelte/transition";
  import type { Lists } from "$lib/lists.svelte";

  let { list }: { list: Lists<T> } = $props();
</script>

{#if list.problem || list.lost.length}
  <div class="problem float" role="alert" transition:fade={{ duration: 160 }}>
    <span class="why">{list.problem || "Not saved."}</span>
    {#if list.lost.length}
      <span class="words">{#each list.lost as x}<q>{x.what}</q>{/each}</span>
      <span class="acts"><button class="btn sm pri" onclick={() => list.again()}>Try again</button><button class="btn sm" onclick={() => { list.lost = []; list.problem = ""; }}>Drop</button></span>
    {/if}
  </div>
{/if}

<style>
  .problem {
    position: sticky; top: calc(var(--top) + 4px); z-index: 5;
    display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px;
    margin: 0 0 14px; padding: 9px 14px; border-radius: 14px;
    font-size: 13.5px; overflow-wrap: anywhere;
  }
  .why { color: var(--bad); }
  .words { flex: 1 1 200px; display: flex; flex-wrap: wrap; gap: 2px 12px; max-height: 6em; overflow-y: auto; }
  .acts { display: flex; gap: 8px; }
</style>
