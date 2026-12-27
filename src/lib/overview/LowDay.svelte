<!-- A low day: three small things in place of the page. Habits wait and lose nothing. -->
<script lang="ts">
  import { clock } from "$lib/clock.svelte";
  import TaskRow from "$lib/TaskRow.svelte";
  import { comingUp } from "./brief";
  import { events, isTomorrow, timeOf } from "./events.svelte";
  import { lows } from "./low.svelte";

  let { today }: { today: string } = $props();
  const list = $derived(lows.shown[today] ?? []);
  // An appointment is no thing to do, but to miss one makes the day worse.
  const next = $derived(comingUp(events.list, +clock()).find((e) => !e.all_day && !isTomorrow(e, clock())));
  const when = $derived.by(() => { const t = next ? timeOf(next, clock()) : ""; return Number(t[0]) >= 0 ? `at ${t}` : t.toLowerCase(); }); // "at 18:00", or "until 06:00" for a night that began yesterday
</script>

<section class="card lowday" data-tell="Three small things, and they are enough today.">
  <h2 class="serif-i">Low day</h2>
  <p>Three small things are enough. Your habits wait and lose nothing.</p>
  {#each list as t (t.text)}
    <TaskRow full it={{ line: 0, raw: "", text: t.text, done: t.done, date: null }} {today} ontoggle={() => lows.tick(today, t.text, !t.done)} />
  {/each}
  {#if next}<p class="next">Today {when}: {next.title}</p>{/if}
  <button class="btn sm" onclick={() => lows.set(today, false)}>Show the whole day again</button>
</section>

<style>
  .lowday { max-width: 620px; margin: 24px auto; padding: 26px 30px 22px; }
  h2 { margin: 0; font-size: 40px; color: var(--accent); }
  p { margin: 2px 0 14px; color: var(--ink-soft); }
  .lowday :global(.row) { min-height: 58px; font-size: 17px; border-top: 1px solid var(--card-line); }
  .lowday :global(.row.full) { align-items: center; }
  .lowday :global(.tick) { width: 30px; height: 30px; }
  .next { margin: 14px 0; }
  .btn { margin-top: 10px; }
  @media (max-width: 720px) { .lowday { margin: 8px 0; padding: 18px 18px 14px; } h2 { font-size: 32px; } }
</style>
