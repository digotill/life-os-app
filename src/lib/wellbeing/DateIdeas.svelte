<!-- Under "Plan a date" when it is due: three ideas near the town, on evenings that are free and right for the weather (dates.rs).
     One press puts one in the calendar, and the date is planned. -->
<script lang="ts">
  import { calm } from "$lib/claude";
  import { openLink } from "$lib/home/home";
  import { shopOf } from "$lib/home/home-logic";
  import type { Step } from "$lib/life/life";
  import { moment, times } from "$lib/life/life-logic";
  import { parse } from "$lib/plan-logic";
  import { attempt } from "$lib/run";
  import { addEvent } from "$lib/shell/do";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { askDates, blind, dates } from "./dates.svelte";

  let { planned, back }: { /** one is in the calendar */ planned: () => unknown; /** and was taken out again */ back: () => unknown } = $props();
  let sending = $state<Step | null>(null), problem = $state("");
  const day = (d: string) => parse(d).toLocaleDateString("en-GB", { weekday: "long", day: "numeric", month: "short" });

  async function toCalendar(s: Step) {
    const at = times(s);
    if (!at || sending) return;
    sending = s;
    const zone = Intl.DateTimeFormat().resolvedOptions().timeZone, kept = [...dates.items], note = dates.note;
    const ok = await attempt(() => addEvent({ title: s.title, start: moment(at.start, zone), end: moment(at.end, zone), location: s.place, note: [s.why, s.tip, s.link].filter(Boolean).join("\n"),
      back: () => { Object.assign(dates, { items: kept, note, done: true }); return back(); } }), () => {}, (m) => (problem = m));
    sending = null;
    if (ok) { dates.clear(); planned(); }
  }
</script>

<div class="dates">
  {#if dates.busy}
    <div class="row" role="status"><b>{dates.doing}</b><span>{dates.secs < 20 ? "This can take a minute." : `${dates.secs} seconds so far. You can leave the page.`}</span><button class="btn sm" onclick={() => dates.stop()}>Stop</button></div>
  {:else}
    {#if dates.problem}<div class="row" role="alert"><span class:bad={!calm(dates.problem)}>{dates.problem}</span><KeyLink problem={dates.problem} /></div>{/if}
    {#each dates.items as s (s)}
      <article>
        <small class="when">{day(s.day)}, {s.start} to {s.end}</small>
        <b>{s.title}</b>
        {#if s.place && s.place.toLowerCase() !== s.title.toLowerCase()}<span>{s.place}</span>{/if}
        {#if s.why}<span>{s.why}</span>{/if}
        {#if s.tip}<span class="tip">{s.tip}</span>{/if}
        <div class="acts"><button class="btn sm pri" aria-label="Put it in the calendar: {s.title}" disabled={!!sending} onclick={() => toCalendar(s)}>{sending === s ? "Adding" : "Put it in the calendar"}</button>{#if s.link}<button class="link" onclick={() => openLink(s.link)}>{s.link.includes("google.com/maps") ? "On the map" : shopOf(s.link)}</button>{/if}</div>
      </article>
    {/each}
    {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
    {#if dates.done && blind.on}<p>Life OS could not read your calendar, so look if you are free.</p>{/if}
    {#if dates.done && dates.note}<p>{dates.note}</p>{/if}
    <div class="acts"><button class="btn sm" onclick={askDates}>{dates.items.length ? "Three others" : "Three ideas"}</button>{#if dates.items.length}<button class="btn sm" onclick={() => dates.clear()}>Close</button>{/if}</div>
  {/if}
</div>

<style>
  .dates { display: grid; gap: 10px; padding: 2px 0 12px 8px; font-size: 14.5px; line-height: 1.4; }
  article { display: grid; gap: 2px; min-width: 0; padding-bottom: 10px; border-bottom: 1px solid var(--card-line); overflow-wrap: anywhere; }
  article b { font-size: 16px; }
  .when { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .tip, p, .row span { color: var(--ink-soft); }
  p { margin: 0; font-size: 14px; }
  .bad.bad { color: var(--accent); }
  .row, .acts { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 10px; }
  article .acts { margin-top: 6px; }
  .link { padding: 6px 4px; color: var(--ink-soft); text-decoration: underline; text-underline-offset: 3px; }
  @media (max-width: 720px) { .btn, .link { min-height: 44px; } }
</style>
