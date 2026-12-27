<!-- A text with the words he looks for marked in it. -->
<script lang="ts">
  import { marked } from "./notes-logic";
  let { text, words }: { text: string; words: string[] } = $props();
</script>

{#if words.length}{#each marked(text, words) as p}{#if p.hit}<mark>{p.t}</mark>{:else}{p.t}{/if}{/each}{:else}{text}{/if}

<style>
  mark { background: var(--accent-tint); color: inherit; border-radius: 3px; box-shadow: 0 0 0 1px var(--accent-tint); }
</style>
