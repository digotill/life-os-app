<!-- The picture of an exercise. Without one, for a name that the library does not know, its first letter. -->
<script lang="ts">
  import { gymLib } from "./lib.svelte";
  let { id, name = "" }: { id?: string; name?: string } = $props();
  let on = $state(false);
</script>

<span class="still" class:none={!id}>{#if id}<img src="/gym/p/{id}{gymLib.body === "female" ? "-f" : ""}.webp" alt="" class:on loading="lazy" decoding="async" draggable="false" onload={() => (on = true)} />{:else}{name.trim()[0]?.toUpperCase() ?? ""}{/if}</span>

<style>
  .still { display: grid; place-items: center; width: 100%; aspect-ratio: 1; border-radius: inherit; color: var(--ink-soft); font-weight: 700; }
  img { display: block; width: 100%; height: 100%; object-fit: contain; opacity: 0; transition: opacity 200ms var(--ease-out); }
  .on { opacity: 1; }
</style>
