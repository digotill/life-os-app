<!-- A number whose digits turn like wheels when it changes. It stands still when the page opens. -->
<script lang="ts">
  let { value, wait = 0 }: { value: number; wait?: number } = $props();
  const digits = $derived([...String(value)].map(Number));
</script>

<span class="roll" style:--w="{wait}ms"><span class="sr">{value}</span>{#each digits as d, i (digits.length - i)}<span class="slot" aria-hidden="true">8<span class="wheel" style:transform="translateY({d * -10}%)">{#each Array(10) as _, n}<b>{n}</b>{/each}</span></span>{/each}</span>

<style>
  .roll { display: inline-flex; font-variant-numeric: tabular-nums; }
  .slot { position: relative; overflow: hidden; color: transparent; clip-path: inset(0); }
  .wheel { position: absolute; inset: 0 auto auto 0; display: grid; color: var(--roll, var(--ink)); transition: transform 420ms var(--spring) var(--w); }
  b { font-weight: inherit; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
</style>
