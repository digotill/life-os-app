<!-- The colour of each calendar, but not of one called Birthdays: those live in people.md. -->
<script lang="ts">
  import type { CalendarStore } from "./store.svelte";
  import Swatches from "./Swatches.svelte";

  let { cal }: { cal: CalendarStore } = $props();
</script>

<ul class="legend pane bare words" data-tell="Your calendars, each in its own colour." aria-label="Calendars">
  {#each cal.calendars.filter((c) => !/^birthdays$/i.test(c.name)) as c (c.id)}
    <li><Swatches {c} name up /></li>
  {/each}
</ul>

<style>
  .legend { display: flex; flex-wrap: wrap; gap: 4px 12px; margin: 0; padding: var(--pane-y, 0) var(--pane-x, 4px); list-style: none; font-size: 12px; color: var(--ink-soft); }
  li { display: inline-flex; }
</style>
