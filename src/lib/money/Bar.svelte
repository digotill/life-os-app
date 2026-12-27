<!-- A spent-of-plan bar. It grows once, and a later visit does not play it again: `id` names it. Only transform moves. -->
<script lang="ts">
  import { morph } from "$lib/viz/morph.svelte";

  let { value, id, over = false }: { value: number; id: string; over?: boolean } = $props();
  // svelte-ignore state_referenced_locally
  const fill = morph(() => [Math.max(0, Math.min(1, value))], `money:${id}`);
</script>

<div class="bar" class:over role="presentation"><i style:transform="scaleX({fill.current[0]})"></i></div>

<style>
  .bar { height: 8px; border-radius: 999px; background: var(--hover); overflow: hidden; }
  i { display: block; height: 100%; border-radius: 999px; background: var(--accent); transform-origin: left; }
  .over i { background: var(--bad); }
</style>
