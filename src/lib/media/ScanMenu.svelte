<!-- "Scan" beside Add photos: the same line as in the bell, with how fast it goes and whether new photos begin by themselves. -->
<script lang="ts">
  import ScanNote from "$lib/shell/ScanNote.svelte";
  import { onBack } from "$lib/ui/back";
  import { pop } from "$lib/ui/pop";
  import { room } from "$lib/ui/room";
  import { scan } from "./scan.svelte";
  import { buttonSays } from "./scan-logic";

  let open = $state(false);
  let el = $state<HTMLElement>();
  $effect(() => (open ? onBack(() => (open = false)) : undefined));
</script>

<svelte:window
  onpointerdown={(e) => { if (open && !el!.contains(e.target as Node)) open = false; }}
  onkeydowncapture={(e) => { if (open && e.key === "Escape") { open = false; e.preventDefault(); e.stopPropagation(); } }}
/>

<div class="scanner" bind:this={el}>
  <button class="btn" aria-haspopup="dialog" aria-expanded={open} onclick={() => (open = !open)}>{buttonSays(scan.now)}</button>
  {#if open}<div class="pop float" role="dialog" aria-label="Scan your photos" use:room transition:pop><ScanNote whole /></div>{/if}
</div>

<style>
  .scanner { position: relative; }
  .btn { font-variant-numeric: tabular-nums; }
  .pop { position: absolute; top: calc(100% + 8px); left: 0; z-index: 20; width: min(380px, calc(100vw - 48px)); padding: 10px; border-radius: 20px; transform-origin: 0 0; }
</style>
