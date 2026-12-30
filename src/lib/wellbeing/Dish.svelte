<!-- The picture of a recipe: his own from the picker, else its paper cover. It fills its box. A right-click changes it. -->
<script lang="ts">
  import { dish } from "$lib/art/names";
  import Paper from "$lib/art/Paper.svelte";
  import { keptAs } from "$lib/media/cover-logic";
  import { pickCover, wideOf } from "$lib/media/covers.svelte";
  let { file, name, whole = false }: { file: string; name: string; /** in a wide box: all of the drawing */ whole?: boolean } = $props();
  const kept = $derived(keptAs("recipe", file)), photo = $derived(wideOf(kept));
  let broken = $state("");
</script>

<span class="dish" role="presentation" oncontextmenu={(e) => { e.preventDefault(); e.stopPropagation(); pickCover(kept, "recipe", true, name); }}>
  {#if photo && broken !== photo}<img src={photo} alt="" draggable="false" decoding="async" loading="lazy" onerror={() => (broken = photo)} />{:else}<Paper kind={dish(name)} {name} {whole} />{/if}
</span>

<style>
  .dish, img { display: block; width: 100%; height: 100%; }
  img { object-fit: cover; }
</style>
