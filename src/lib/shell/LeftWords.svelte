<!-- Words from a form that was open when Life OS ended without a word (left.svelte.ts). They can be copied, and stay until Done is pressed. -->
<script lang="ts">
  import { fade } from "svelte/transition";
  import { left, nameOf, seen } from "./left.svelte";

  let copied = $state(-1);
  const copy = (words: string, i: number) => navigator.clipboard.writeText(words).then(() => (copied = i), () => (copied = -1));
</script>

{#if left.words.length}
  <section class="leftwords float" aria-label="Words that were not saved" transition:fade={{ duration: 160 }}>
    <h2>Life OS ended before this was saved</h2>
    <ul class="nobar">
      {#each left.words as w, i (i)}
        <li>
          <div><small>{[nameOf(w.page), w.what].filter(Boolean).join(", ") || "A line"}</small><p>{w.words}</p></div>
          <button class="btn sm" onclick={() => copy(w.words, i)}>{copied === i ? "Copied" : "Copy"}</button>
        </li>
      {/each}
    </ul>
    <button class="btn pri" onclick={seen}>Done</button>
  </section>
{/if}

<style>
  .leftwords { position: fixed; z-index: 60; right: 20px; bottom: 20px; width: min(400px, calc(100vw - 32px)); display: grid; gap: 12px; padding: 18px 20px; border-radius: 22px; }
  h2 { margin: 0; font-size: 18px; }
  ul { margin: 0; padding: 0; list-style: none; max-height: 40vh; overflow-y: auto; }
  li { display: flex; align-items: flex-start; gap: 12px; padding: 8px 0; }
  li div { flex: 1; min-width: 0; }
  small { color: var(--ink-soft); font-size: 13px; }
  p { margin: 2px 0 0; white-space: pre-wrap; overflow-wrap: anywhere; }
  li .btn { flex: none; min-width: 74px; }
  .pri { justify-self: end; }
  @media (max-width: 720px) { .leftwords { right: 16px; bottom: calc(136px + env(safe-area-inset-bottom, 0px)); } .btn { min-height: 44px; } }
</style>
