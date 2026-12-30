<!-- A few facts of one title: the name at the left, the value at the right. One without a value is left out. -->
<script lang="ts">
  let { list }: { list: [string, string | number | false | undefined][] } = $props();
</script>

<dl>{#each list.filter(([, v]) => v) as [name, value] (name)}<div><dt>{name}</dt><dd>{value}</dd></div>{/each}</dl>

<style>
  dl { display: grid; gap: 11px; margin: 0; }
  div { display: flex; justify-content: space-between; gap: 16px; font-size: 15.5px; }
  dt { flex: none; color: var(--ink-soft); }
  dd { min-width: 0; margin: 0; font-weight: 700; text-align: right; overflow-wrap: anywhere; font-variant-numeric: tabular-nums; }
</style>
