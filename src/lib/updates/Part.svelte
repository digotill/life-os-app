<!-- One part of the page: its name on the left, what it says on the right. In a narrow window the name stands above. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  let { id, name, accent = "", tell, busy = false, middle = false, children }: { id: string; name: string; accent?: string; /** the tutorial's sentence */ tell: string; busy?: boolean; /** its name above it and all in the middle of the page */ middle?: boolean; children: Snippet } = $props();
</script>

<section class="part" class:middle data-part={id} data-tell={tell} aria-labelledby="part-{id}" aria-busy={busy}>
  <h2 class="media-h" id="part-{id}">{name}{accent ? ` ${accent}` : ""}</h2>
  <div class="body">{@render children()}</div>
</section>

<style>
  .part { display: grid; grid-template-columns: 190px minmax(0, 1fr); gap: 0 36px; }
  .body { min-width: 0; }
  .part.middle { grid-template-columns: minmax(0, 1fr); gap: 16px; }
  .middle h2 { text-align: center; }
  @container updates (max-width: 860px) {
    .part { grid-template-columns: minmax(0, 1fr); gap: 10px; }
  }
  @media (max-width: 720px) { .part { gap: 6px; } }
</style>
