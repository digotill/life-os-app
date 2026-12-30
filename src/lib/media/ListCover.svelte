<!-- The square cover of a playlist: four covers of its songs, else one, else a cut-paper tape with its letter. -->
<script lang="ts">
  import { url } from "./library";
  import { coversOf, type Own } from "./playlist-logic";
  import Sleeve from "./Sleeve.svelte";

  let { files, name, grow }: { files: (Own | undefined)[]; name: string; /** see Cover */ grow?: string } = $props();
  const pics = $derived(coversOf(files));
</script>

{#if pics.length === 4}
  <span class="four" data-grow={grow} aria-hidden="true">{#each pics as p (p)}<img src={url(p)} alt="" draggable="false" decoding="async" loading="lazy" />{/each}</span>
{:else}<Sleeve {name} like="tape" src={pics[0] && url(pics[0])} {grow} />{/if}

<style>
  .four { display: grid; grid-template: 1fr 1fr / 1fr 1fr; width: 100%; aspect-ratio: 1; border-radius: inherit; overflow: hidden; background: var(--hover); }
  .four img { display: block; width: 100%; height: 100%; min-width: 0; min-height: 0; object-fit: cover; pointer-events: none; }
</style>
