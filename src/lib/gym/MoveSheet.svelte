<!-- How an exercise goes, over the workout or the plan it is looked up from. -->
<script lang="ts">
  import Sheet from "$lib/mind/Sheet.svelte";
  import MoveView from "./MoveView.svelte";
  import type { Move } from "./library";
  let { move, name, onclose }: { move: Move; /** as the user calls it */ name: string; onclose: () => void } = $props();
</script>

<Sheet label="How {name} goes" wide {onclose}>
  {#snippet head()}<h2>{name}</h2>{/snippet}
  {#snippet foot()}<button class="btn pri" onclick={onclose}>Done</button>{/snippet}
  <MoveView {move} />
</Sheet>

<style>
  h2 { flex: 1; min-width: 0; margin: 4px 0 10px; font-size: 26px; font-weight: 700; overflow-wrap: anywhere; }
</style>
