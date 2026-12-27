<!-- Under the picture of one title: what is in it at the left, what is worth knowing at the right. Narrow: one under the other. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  let { children, side }: { children: Snippet; side: Snippet } = $props();
</script>

<div class="two"><div>
  <div class="left">{@render children()}</div>
  <aside>{@render side()}</aside>
</div></div>

<style>
  .two { container-type: inline-size; }
  .two > div { display: grid; grid-template-columns: minmax(0, 1fr) 350px; gap: 16px; align-items: start; }
  .left, aside { min-width: 0; display: grid; gap: 16px; grid-template-columns: minmax(0, 1fr); }
  @container (max-width: 860px) { .two > div { grid-template-columns: minmax(0, 1fr) 270px; } }
  @container (max-width: 700px) { .two > div { grid-template-columns: minmax(0, 1fr); } }
  @media (max-width: 720px) { .two > div, .left, aside { gap: 12px; } }
</style>
