<!-- From six in the evening: all that was done today in one quiet list, and how tomorrow starts. It never says what was not done. -->
<script lang="ts">
  import { clock } from "$lib/clock.svelte";
  import { focus } from "$lib/focus.svelte";
  import { readSessions, type Session as Workout } from "$lib/gym/gym";
  import { cleaning, type Job } from "$lib/home/home";
  import { upcomingBirthdays } from "$lib/life/life-logic";
  import { focusLog } from "$lib/plan";
  import type { Session } from "$lib/plan-logic";
  import { habitList, todoList } from "$lib/plan-lists.svelte";
  import { comingUp, firstCard } from "./brief";
  import { cardOff } from "$lib/ui/edits.svelte";
  import { dayFile as day } from "./day.svelte";
  import { did, NIGHT } from "./day-logic";
  import { events, isTomorrow, timeOf } from "./events.svelte";
  import { notes } from "./kept.svelte";
  import { pageOn, type Summary } from "./overview";

  let { sum }: { sum: Summary | null } = $props();
  let gym = $state.raw<Workout[]>([]), minutes = $state.raw<Session[]>([]), jobs = $state.raw<Job[]>([]);
  // Each read fails alone: a broken file leaves out its own lines and nothing else.
  const load = () => {
    if (pageOn("/fitness")) readSessions().then((x) => (gym = x), () => {});
    if (pageOn("/plan/focus")) focusLog().then((x) => (minutes = x), () => {});
    if (pageOn("/wellbeing/self-care")) cleaning().then((x) => (jobs = x), () => {});
  };
  $effect(() => {
    focus.saved;
    load();
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });

  const today = $derived(day.today);
  const list = $derived([
    ...did({
      today, top: day.date === today ? day.top : [], tasks: todoList.shown, ticked: notes.now.ticked,
      habits: habitList.shown.ticks[today] ?? [], gym, focus: minutes, jobs,
    }),
    ...(sum?.journal_today ? ["Wrote in the journal"] : []),
  ]);
  const now = $derived(clock());
  /** The first card says already how tomorrow starts, or has it in its small lines. */
  const said = $derived.by(() => { if (cardOff("overview", "now")) return []; const c = firstCard(events.list, +now, now.getHours() >= NIGHT && pageOn("/calendar")); return [...(c.pick ? [c.pick.ev.id] : []), ...c.rest.map((e) => e.id)]; });
  const next = $derived.by(() => { const e = comingUp(events.list, +now).find((e) => isTomorrow(e, now)); return e && said.includes(e.id) ? undefined : e; });
  const births = $derived(upcomingBirthdays(sum?.births ?? [], today).filter((b) => b.days <= 7));
</script>

<section class="card did">
  <h2>Done today</h2>
  {#if list.length}
    <ul class="scrolls">{#each list as t, i (i)}<li><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg>{t}</li>{/each}</ul>
  {:else}<p>Nothing yet. What you tick today stands here.</p>{/if}
  <div class="next">
    {#if sum && !sum.journal_today && pageOn("/journal")}<a href="/journal">Write a line about today</a>{/if}
    {#if next}<span>Tomorrow, {timeOf(next, now)}: {next.title}</span>{/if}
    {#each births as b, i (i)}<a href="/calendar/details#birthdays">{b.name} has a birthday {b.days === 0 ? "today" : b.days === 1 ? "tomorrow" : `in ${b.days} days`}</a>{/each}
  </div>
</section>

<style>
  .did { padding: 18px 22px 14px; --edge: 22px; }
  h2 { margin: 0 0 8px; font-size: 19px; font-weight: 700; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 7px; max-height: 300px; overflow-y: auto; }
  li { display: flex; align-items: flex-start; gap: 10px; overflow-wrap: anywhere; }
  svg { flex: none; width: 18px; height: 18px; margin-top: 1px; padding: 2px; border-radius: 50%; background: var(--gold-soft); fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  p { margin: 0; color: var(--ink-soft); }
  .next { display: grid; gap: 2px; margin-top: 12px; padding-top: 8px; border-top: 1px solid var(--card-line); font-size: 13.5px; color: var(--ink-soft); }
  .next:empty { display: none; }
  .next > * { min-height: 26px; display: flex; align-items: center; }
  .next a { font-weight: 600; color: var(--accent); text-decoration: none; }
  @media (max-width: 720px) { .did { padding: 14px 16px 12px; --edge: 16px; } .next a { min-height: 44px; } }
</style>
