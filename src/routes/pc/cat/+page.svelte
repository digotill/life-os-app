<!-- PC > Cat: our own cat that follows the mouse (src-tauri/src/pet). The phone has no mouse and no such page. -->
<script lang="ts">
  import { onPhone } from "$lib/phone";
  import Pet from "$lib/pc/Pet.svelte";
  import Problem from "$lib/ui/Problem.svelte";

  let problem = $state("");
  const fail = (e: unknown) => (problem = String(e));
</script>

<header class="page-head"><div><h1 class="page-title rise" style="--d: 40ms">Cat</h1></div></header>
<Problem text={problem} />
{#if !onPhone()}<div class="rise" style="--d: 90ms"><Pet onerror={fail} /></div>{/if}
