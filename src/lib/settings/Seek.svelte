<!-- The search beside the title of a page. `marks`: its words are marked on the page as long as they stand here.
     `onenter`: what Enter does. -->
<script lang="ts">
  import { Marks } from "$lib/shell/find";

  let { q = $bindable(""), hint, label, marks = false, onenter }: { q: string; hint: string; label: string; marks?: boolean; onenter?: () => void } = $props();
  const held = new Marks("seek", true);
  $effect(() => { if (marks) held.set(q); });
  $effect(() => () => held.stop());
</script>

<label class="find seek pane rise" style="--d: 70ms">
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10.5 4a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13M15.5 15.5L20 20" /></svg>
  <input type="search" bind:value={q} placeholder={hint} aria-label={label} autocomplete="off" spellcheck="false" onkeydown={(e) => { if (onenter && e.key === "Enter" && !e.isComposing && !e.repeat) { e.preventDefault(); onenter(); } }} />
</label>

<style>
  .seek { display: flex; align-items: center; gap: 10px; width: 230px; min-height: 42px; padding: 0 14px; border-radius: 999px; background: var(--glass-see) var(--glass); border: 1px solid var(--glass-edge); box-shadow: var(--shadow); }
  svg { flex: none; width: 17px; height: 17px; fill: none; stroke: var(--ink-soft); stroke-width: 1.9; stroke-linecap: round; }
  input { flex: 1; min-width: 0; min-height: 40px; padding: 0; border: 0; background: none; font-size: 15px; }
  @media (max-width: 720px) { .seek { width: 100%; min-height: 46px; } input { min-height: 44px; } }
</style>
