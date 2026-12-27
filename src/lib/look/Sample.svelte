<!-- A piece of Overview as it is today, to try a look on. It only shows: no press gets in. -->
<script lang="ts">
  import { untrack } from "svelte";
  import Countdown from "$lib/overview/Countdown.svelte";
  import { dayFile as day } from "$lib/overview/day.svelte";
  import { events } from "$lib/overview/events.svelte";
  import EveryDay from "$lib/overview/EveryDay.svelte";
  import Hello from "$lib/overview/Hello.svelte";
  import Now from "$lib/overview/Now.svelte";
  import Things from "$lib/overview/Things.svelte";
  import { prefs } from "$lib/prefs.svelte";
  import { columnsOf } from "$lib/ui/cards-logic";

  $effect(() => untrack(() => { void day.load(); void events.load(); }));
  const CARDS = [{ id: "now", label: "" }, { id: "things", label: "" }, { id: "habits", label: "", col: 1 }, { id: "countdown", label: "", col: 1 }];
  const cols = $derived(columnsOf(prefs.cards.overview, CARDS, 2)); // as they stand on Overview
</script>

<div class="sample" inert aria-hidden="true">
  <div class="at">
    <Hello date={day.today} today={day.today} open={false} />
    <div class="two">
      {#each cols as col, i (i)}<div class="col">{#each col.filter((c) => !c.off) as { id } (id)}{#if id === "now"}<Now whole={false} />{:else if id === "things"}<Things reset={null} />{:else if id === "habits"}<EveryDay />{:else}<Countdown />{/if}{/each}</div>{/each}
    </div>
  </div>
</div>

<style>
  .sample { container-type: inline-size; position: relative; min-width: 0; overflow: hidden; margin: 0 -12px; padding: 0 12px; }
  .at { zoom: 0.76; }
  .two { display: grid; grid-template-columns: minmax(0, 1.22fr) minmax(0, 1fr); gap: 16px; align-items: start; }
  @container (max-width: 560px) { .two { grid-template-columns: minmax(0, 1fr); } }
  .col { --above: 0px; display: grid; grid-template-columns: minmax(0, 1fr); gap: 16px; }
</style>
