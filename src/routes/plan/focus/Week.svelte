<!-- The minutes of this week, a bar for each day. The older days and weeks stand behind a press. -->
<script lang="ts">
  import Art from "$lib/art/Art.svelte";
  import { fmtDate } from "$lib/fmt";
  import { phone } from "$lib/phone";
  import { focusTotals, hm, monday, parse, plus, type Session } from "$lib/plan-logic";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Columns from "$lib/viz/Columns.svelte";
  import { tip } from "$lib/viz/tip";

  let { log, loaded, today, bar = $bindable() }: { log: Session[]; loaded: boolean; today: string; /** the bar of today */ bar?: HTMLElement } = $props();

  let older = $state(false);
  const totals = $derived(focusTotals(log, today));
  const sum = (from: string, to: string) => log.reduce((n, s) => (s.date >= from && s.date <= to ? n + s.minutes : n), 0);
  const days = $derived(Array.from({ length: 7 }, (_, i) => { const date = plus(monday(today), i); return { date, minutes: sum(date, date) }; }));
  const best = $derived(Math.max(...days.map((d) => d.minutes)));
  const full = $derived(Math.max(60, best)); // the height of a bar: an hour, or the best day
  // Eight weeks, oldest first, each Monday to Sunday.
  const weeks = $derived(Array.from({ length: 8 }, (_, i) => { const from = plus(monday(today), (i - 7) * 7); return { from, minutes: sum(from, plus(from, 6)) }; }));
  const long = (d: string) => fmtDate(parse(d), { weekday: "long" }), short = (d: string) => fmtDate(parse(d), { day: "numeric", month: "short" });
</script>

<section class="week pane bare rise" style="--d: 110ms" data-tell="Your focus minutes for each day of this week.">
  {#if loaded && !log.length}
    <div class="none"><Art name="empty/focus" width={phone.current ? 130 : 180} /><div><h2>This week</h2><p>Nothing yet. The minutes of the clock land here.</p></div></div>
  {:else}
    <header><h2>This week</h2>{#if loaded}<b class="sum big">{totals.week} {totals.week === 1 ? "minute" : "minutes"}</b>{/if}</header>
    {#if loaded}
      <ol>
        {#each days as d (d.date)}
          <li class:now={d.date === today} use:tip={`${long(d.date)}: ${d.minutes ? hm(d.minutes) : "none"}`}>
            <span class="n big">{d.minutes || ""}</span>
            {#if d.date === today}<span class="track" bind:this={bar}><i style:transform="translateY({(1 - d.minutes / full) * 100}%)"></i></span>
            {:else}<span class="track"><i style:transform="translateY({(1 - d.minutes / full) * 100}%)"></i></span>{/if}
            <span class="day" aria-label={long(d.date)}>{long(d.date)[0]}</span>
          </li>
        {/each}
      </ol>
      <p class="say">{!totals.today ? "Nothing today yet." : totals.today >= best ? `Today ${hm(totals.today)}, your best day this week.` : `Today ${hm(totals.today)}. Your best day this week: ${hm(best)}.`}
        <button class="more" aria-expanded={older} onclick={() => (older = !older)}>{older ? "Only this week" : "Older weeks"}</button></p>
      {#if older}
        <div class="old">
          <h3>Last 7 days</h3>
          <Columns id="days" height={90} cols={totals.days.map((d) => ({ value: d.minutes, hi: d.date === today, label: long(d.date).slice(0, 3), tip: `${long(d.date)}: ${d.minutes ? hm(d.minutes) : "none"}` }))} />
          <h3>Last 8 weeks</h3>
          <Columns id="weeks" height={90} cols={weeks.map((w, i) => ({ value: w.minutes, hi: i === 7, label: i % 2 ? short(w.from) : "", tip: `Week of ${short(w.from)}: ${w.minutes ? hm(w.minutes) : "none"}` }))} />
        </div>
      {/if}
    {:else}<Skeleton id="focus.week" lines={3} h={180} />{/if}
  {/if}
</section>

<style>
  .week { min-width: 0; }
  header { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; }
  h2 { margin: 0; font-size: 20px; font-weight: 700; }
  .sum { font-size: 16px; font-weight: 400; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  ol { list-style: none; display: flex; justify-content: space-between; margin: 8px 0 0; padding: 0; }
  li { display: grid; justify-items: center; width: 34px; border-radius: 10px; }
  .n { height: 22px; font-size: 14.5px; white-space: nowrap; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .track { display: block; width: 34px; height: 92px; border-radius: 9px; overflow: hidden; background: var(--accent-tint); }
  .track i { display: block; height: 100%; background: var(--accent); transition: transform 560ms var(--spring); }
  .day { font-size: 15px; line-height: 24px; color: var(--ink-soft); }
  .now .day { color: var(--accent); font-weight: 700; }
  .say { display: flex; flex-wrap: wrap; align-items: center; gap: 0 12px; margin: 6px 0 0; color: var(--ink-soft); }
  .more { min-height: 28px; padding: 2px 0; border-radius: 9px; font-weight: 600; color: var(--accent); }
  @media (hover: hover) and (pointer: fine) { .more:hover { text-decoration: underline; text-underline-offset: 3px; } }
  .old { margin-top: -4px; }
  h3 { margin: 14px 0 8px; font-size: 15px; font-weight: 600; color: var(--ink-soft); }
  .none { display: flex; align-items: center; gap: 24px; }
  .none > :global(.art) { flex: none; margin: 0; }
  .none p { margin: 6px 0 0; color: var(--ink-soft); }
  @media (max-width: 720px) { .more { min-height: 44px; } .none { gap: 14px; } }
</style>
