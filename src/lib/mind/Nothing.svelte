<!-- Nothing here: no note yet, or none with these words. A picture, one line, and what to do next. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import Art from "$lib/art/Art.svelte";
  let { art, text, tell, children }: { art: string; text: string; tell: string; children?: Snippet } = $props();
</script>

<section class="none rise" data-tell={tell}>
  <Art name="empty/{art}" width={200} />
  <p>{text}</p>
  {@render children?.()}
</section>

<style>
  .none { display: grid; justify-items: center; gap: 14px; padding: 34px 20px 40px; text-align: center; }
  p { margin: 0; font-size: 16px; font-weight: 600; text-wrap: balance; }
</style>
