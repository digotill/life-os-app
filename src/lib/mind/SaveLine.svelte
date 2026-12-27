<!-- One quiet line under a text that saves itself: that it does, that it is writing, that it is saved, or that it is not yet. -->
<script lang="ts">
  import type { Keeper } from "./keep.svelte";
  let { of }: { of: Keeper<any> } = $props();
  let wrote = $state<string>(); // the text that was typed in
  $effect(() => { if (!of.saved) wrote = of.id; });
</script>

<p>{of.problem ? "Not saved yet. Your words stay here." : !of.saved ? "Writing" : wrote !== undefined && wrote === of.id ? "Saved." : "It saves by itself."}</p>

<style>
  p { margin: 0; min-height: 20px; text-align: right; font-size: 14px; color: var(--ink-soft); }
</style>
