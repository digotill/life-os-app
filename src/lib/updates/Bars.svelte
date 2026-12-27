<!-- The place of something still being made. With less motion asked for by Windows the bars stand still and the text does not settle. -->
<script lang="ts">
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { calm } from "./move";
  let { id = "", lines = 3, h = 0 }: { id?: string; lines?: number; h?: number } = $props();
</script>

{#if calm()}<div class="still" aria-hidden="true" style:min-height={h ? `${h}px` : undefined}>{#each { length: lines } as _, i}<i style:width="{[62, 84, 48, 73][i % 4]}%"></i>{/each}</div>
{:else}<Skeleton {id} {lines} {h} />{/if}

<style>
  .still { display: grid; gap: 14px; align-content: space-around; padding: 4px 0; }
  i { display: block; height: 12px; border-radius: 999px; background: color-mix(in oklab, currentColor 13%, transparent); }
</style>
