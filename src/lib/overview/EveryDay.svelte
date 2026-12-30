<!-- Habits and daily goals of the day, with the days before it. It and the one before can be ticked: in the morning one remembers the evening. All weeks stand behind "All habits". -->
<script lang="ts">
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Art from "$lib/art/Art.svelte";
  import { fmtDate } from "$lib/fmt";
  import { keepFresh } from "$lib/lists.svelte";
  import { habitList as habits } from "$lib/plan-lists.svelte";
  import { phone } from "$lib/phone";
  import { parse, plus, spares } from "$lib/plan-logic";
  import { dayFile as day } from "./day.svelte";
  import { lows } from "./low.svelte";
  import Goals from "./Goals.svelte";
  import HabitWeek from "./HabitWeek.svelte";

  keepFresh(habits);
  const colors = ["var(--ring-1)", "var(--ring-2)", "var(--ring-3)", "var(--ring-4)", "var(--ring-5)", "var(--ring-6)"]; // as on the habits page
  const FEW = 7;
  let all = $state(false);
  const list = $derived(habits.shown.list);
  const fits = $derived(phone.current ? 5 : 7); // a finger needs the room
  const days = $derived(Array.from({ length: fits }, (_, i) => plus(day.date, i + 1 - fits)));
</script>

<section class="card every" data-grow="ov-habits">
  <header><h2>Every day</h2><a href="/overview/habits">All habits</a></header>
  {#if habits.problem}<p class="problem" role="alert">{habits.problem}</p>{/if}
  {#if !habits.loaded || !day.loaded}<Skeleton id="ov.every" lines={4} h={190} />
  {:else}
    {#if list.length}
      <div class="line head" aria-hidden="true"><span></span><div class="days" style:--n={days.length}>{#each days as d}<span class:now={d === day.date}>{fmtDate(parse(d), { weekday: "narrow" })}</span>{/each}</div></div>
      {#each all ? list : list.slice(0, FEW) as h, r (h)}
        <div class="line"><span class="name">{h}</span><HabitWeek habit={h} {days} only={days.slice(-2)} today={day.today} ticks={habits.shown.ticks} spare={spares(habits.shown.ticks, h, day.today, lows.shown)} color={colors[r % colors.length]} row={r} onpress={(d, done) => habits.tick(h, d, done)} /></div>
      {/each}
      {#if list.length > FEW}<button class="more" onclick={() => (all = !all)}>{all ? "Show fewer" : "Show all"}</button>{/if}
    {:else if !habits.problem}
      <div class="empty"><Art name="empty/habits" width={120} /><p>No habits yet. <a href="/overview/habits?new=1">New habit</a></p></div>
    {/if}
    <Goals bind:goals={day.goals} onsave={() => day.save()} />
  {/if}
</section>

<style>
  .every { padding: 18px 22px 12px; }
  header { display: flex; align-items: baseline; justify-content: space-between; margin-bottom: 4px; }
  h2 { margin: 0; font-size: 19px; font-weight: 700; }
  header a { display: inline-flex; align-items: center; min-height: 28px; font-size: 13px; font-weight: 600; color: var(--accent); text-decoration: none; }
  .problem { margin: 0 0 6px; color: var(--bad); font-size: 13px; }
  .line { display: grid; grid-template-columns: minmax(0, 1fr) 224px; align-items: center; gap: 12px; min-height: 42px; --dot: 28px; --reach: -8px -6px; }
  .line.head { min-height: 20px; }
  .days { display: grid; grid-template-columns: repeat(var(--n), minmax(0, 1fr)); justify-items: center; font-size: 12px; font-weight: 600; color: var(--ink-faint); }
  .days .now { color: var(--accent); }
  .name { overflow-wrap: anywhere; line-height: 1.25; }
  .more { min-height: 32px; padding: 0; font-size: 13px; font-weight: 600; color: var(--ink-soft); }
  .empty { display: grid; justify-items: center; padding: 8px 0; }
  .empty p { margin: 4px 0; color: var(--ink-soft); }
  .empty a { color: var(--accent); font-weight: 600; }
  @media (max-width: 720px) {
    .every { padding: 14px 16px 8px; }
    header a, .more { min-height: 44px; }
    .line { grid-template-columns: minmax(0, 1fr) 182px; min-height: 48px; --reach: -8px -4px; }
    .line.head { min-height: 20px; }
  }
  @container half (max-width: 900px) { .line { grid-template-columns: minmax(0, 1fr) 176px; --dot: 24px; } } /* or a name breaks in the middle of a word */
</style>
