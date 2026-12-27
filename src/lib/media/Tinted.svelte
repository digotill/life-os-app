<!-- A page that wears the colours of a title's cover while `title` is set. The ground fades in behind it; a grey cover changes nothing. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { fade } from "svelte/transition";
  import { tintOf, schemeOf } from "./tints.svelte";

  let { title, children }: { title: string; children: Snippet } = $props();
  const tint = $derived(tintOf(title));
</script>

<div class:tinted={!!tint} data-scheme={schemeOf(tint)} style={tint}>
  {#if tint}<div class="wash" style="position: fixed" transition:fade={{ duration: 240 }}></div><div class="wash strips" style="position: fixed" aria-hidden="true" transition:fade={{ duration: 240 }}></div>{/if}
  {@render children()}
</div>
