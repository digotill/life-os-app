<!-- The small signs of the calendar: a cake for a birthday, a barbell for the gym plan, a tick when it is done. The words beside them say the same. -->
<script lang="ts">
  let { is }: { is: "cake" | "gym" | "done" } = $props();
  const LINES = {
    cake: "M3 13.5h10M3.8 13.5V9.2a1.4 1.4 0 0 1 1.4-1.4h5.6a1.4 1.4 0 0 1 1.4 1.4v4.3M3.8 10.8c1 .9 1.8.9 2.8 0 1-.9 1.8-.9 2.8 0 1 .9 1.8.9 2.8 0M8 7.8V5.6M8 3.6c.8-.7.8-1.3 0-2.1-.8.8-.8 1.4 0 2.1z",
    gym: "M2 6.4v3.2M4.4 4.4v7.2M11.6 4.4v7.2M14 6.4v3.2M4.4 8h7.2",
    done: "M3.5 8.5l3 3 6-7",
  };
</script>

<svg class="mark" viewBox="0 0 16 16" aria-hidden="true"><path d={LINES[is]} /></svg>

<style>
  .mark { flex: none; width: 1.25em; height: 1.25em; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
</style>
