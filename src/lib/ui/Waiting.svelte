<!-- The tiles of a wall that wait for their turn (slowly.svelte.ts), as plain boxes. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { outline } from "$lib/media/justify";

  let { rows }: { /** row by row from the top */ rows: Parameters<typeof outline>[0] } = $props();
  const top = $derived(rows[0]?.top ?? 0), end = $derived(rows.at(-1));
</script>

<!-- One drawing for all of them: 45 elements that move in each frame took 2.4 ms, this takes 0.5. -->
<svg style:top="{top}px" style:height="{end ? end.top + end.h - top : 0}px" aria-hidden="true"><path d={outline(rows, top, phone.current ? 8 : 14)} /></svg>

<style>
  svg { position: absolute; left: 0; width: 100%; fill: var(--hover); pointer-events: none; } /* a tile before its picture looks the same */
</style>
