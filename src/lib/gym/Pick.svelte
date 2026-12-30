<!-- The exercises over a workout or a plan, to add from. In a running workout it shuts after one, in the plan it stays for more. -->
<script lang="ts">
  import Sheet from "$lib/mind/Sheet.svelte";
  import Finder from "./Finder.svelte";
  import type { Move } from "./library";
  let { known, picked, stays = false, onpick, onclose }: { known: string[]; picked: string[]; stays?: boolean; onpick: (name: string, move?: Move) => void; onclose: () => void } = $props();
</script>

<Sheet label="Add an exercise" wide {onclose}>
  {#snippet head()}<h2>Add an exercise</h2>{/snippet}
  {#snippet foot()}<button class="btn" class:pri={stays} onclick={onclose}>{stays ? "Done" : "Close"}</button>{/snippet}
  <div class="tall"><Finder {known} {picked} onpick={(n, m) => { onpick(n, m); if (!stays) onclose(); }} /></div>
</Sheet>

<style>
  h2 { flex: 1; margin: 4px 0 10px; font-size: 26px; font-weight: 700; }
  .tall { min-height: 62vh; padding: 3px 6px 3px 3px; } /* so the window does not change its size with each letter */
</style>
