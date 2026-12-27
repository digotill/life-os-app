<!-- The one filled card of a Wellbeing page: what is now, in big letters. `side` stands at its right. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { label, title, side, children }: { label: string; title: string; side?: Snippet; children?: Snippet } = $props();
</script>

<section class="card lead fill rise" data-tell="What comes now; start it or tick it here." data-real="A tick is saved in your real file.">
  <div class="say">
    <p class="label">{label}</p>
    <h2 class="serif-i">{title}</h2>
    {@render children?.()}
  </div>
  {@render side?.()}
</section>

<style>
  .lead { display: flex; align-items: center; gap: 36px; padding: 24px 28px; }
  .say { flex: 1 1 0; min-width: min(300px, 100%); }
  .label { margin: 0; font-size: 14.5px; font-weight: 700; color: var(--fill-label); }
  h2 { margin: 2px 0 8px; font-size: 50px; font-weight: 400; line-height: 1.05; overflow-wrap: anywhere; }
  .lead :global(.btn) { background: var(--accent-ink); border-color: transparent; color: var(--accent); }
  @media (max-width: 1000px) { .lead { flex-direction: column; align-items: stretch; gap: 10px; } }
  @media (max-width: 720px) { .lead { padding: 16px 18px; } h2 { font-size: 38px; } }
</style>
