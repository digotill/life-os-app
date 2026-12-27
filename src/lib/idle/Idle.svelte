<!-- The idle screen's place in the layout. The drawing loads only when it opens. -->
<script lang="ts">
  import { idle } from "./away.svelte";
</script>

<!-- A new screen each time, also when it opens again while the last one still lets the page through. Each takes itself off the list. -->
{#each idle.screens as n (n)}
  {#await import("./Screen.svelte") then { default: Screen }}<Screen {n} />{/await}
{/each}
