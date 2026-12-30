<!-- Overview: one thing first. What is now, what must happen today, and the habits. The rest stands behind a press. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { fade } from "svelte/transition";
  import { watchZone } from "$lib/calendar/zone";
  import { clock } from "$lib/clock.svelte";
  import { keepFresh } from "$lib/lists.svelte";
  import { parse, ymd } from "$lib/plan-logic";
  import { isOff } from "$lib/prefs-logic";
  import { prefs } from "$lib/prefs.svelte";
  import { remember } from "$lib/remember";
  import Schedule from "$lib/Schedule.svelte";
  import type { Edition } from "$lib/updates/types";
  import Countdown from "$lib/overview/Countdown.svelte";
  import { dayFile as day } from "$lib/overview/day.svelte";
  import Did from "$lib/overview/Did.svelte";
  import { events } from "$lib/overview/events.svelte";
  import EveryDay from "$lib/overview/EveryDay.svelte";
  import Hello from "$lib/overview/Hello.svelte";
  import { notes } from "$lib/overview/kept.svelte";
  import { lows } from "$lib/overview/low.svelte";
  import DayHelp from "$lib/mind/DayHelp.svelte";
  import { onPhone } from "$lib/phone";
  import { AREAS } from "$lib/nav";
  import LowDay from "$lib/overview/LowDay.svelte";
  import More from "$lib/overview/More.svelte";
  import Now from "$lib/overview/Now.svelte";
  import { factsOf, noteFacts, pageOn, summary, type Summary } from "$lib/overview/overview";
  import Tonight from "$lib/overview/Tonight.svelte";
  import { NIGHT } from "$lib/overview/day-logic";
  import Pc from "$lib/overview/Pc.svelte";
  import PutAway from "$lib/overview/PutAway.svelte";
  import { usedNow } from "$lib/overview/visits";
  import Things from "$lib/overview/Things.svelte";
  import WeekStrip from "$lib/overview/WeekStrip.svelte";
  import { closes } from "$lib/shell/first.svelte";
  import Cards from "$lib/ui/Cards.svelte";
  import { edits } from "$lib/ui/edits.svelte";
  import EditCards from "$lib/ui/EditCards.svelte";

  const was = remember("overview", () => ({ sum, paper, more }));
  let sum: Summary | null = $state.raw(was.sum ?? null);
  let paper: number = $state(was.paper ?? 0); // minutes to read of today's Updates, 0 when there is no page of today
  let more: boolean = $state(was.more ?? false);
  let strip = $state(day.date !== day.today);
  let helped = $state(false);
  closes(() => strip || helped || day.date !== day.today, () => { pick(day.today); strip = helped = false; });
  let problem = $state("");

  keepFresh(lows);
  function load() {
    day.load().then(() => notes.visit(day.today));
    events.load();
    summary(ymd(new Date())).then((s) => { sum = s; noteFacts(factsOf(s)); problem = ""; }, (e) => (problem = String(e)));
    if (pageOn("/updates")) invoke<Edition | null>("updates_today").then((e) => (paper = e?.date === ymd(new Date()) ? Math.max(1, Math.round(e.minutes || 0)) : 0), () => {});
  }
  $effect(() => {
    load();
    window.addEventListener("focus", load);
    for (const e of ["online", "calendar"]) window.addEventListener(e, events.load); // "calendar": an event was saved, here or in the other half
    return () => { window.removeEventListener("focus", load); for (const e of ["online", "calendar"]) window.removeEventListener(e, events.load); };
  });
  usedNow(); // a day of use, before the question is made
  $effect(watchZone);
  $effect(() => { if (ymd(clock()) !== day.today) load(); }); // the window stayed open past midnight

  const here = $derived(day.date === day.today);
  const low = $derived(here && !!lows.shown[day.today]);
  const late = $derived(clock().getHours() >= 18);
  const editing = $derived(edits.page === "overview");
  // From eight: what is still open, and tomorrow. "The whole list" brings the day back until midnight.
  const LIST = "overview.list";
  let list = $state(localStorage.getItem(LIST) ?? "");
  const night = $derived(here && clock().getHours() >= NIGHT);
  const calm = $derived(night && !editing && list !== day.today && !day.draft.text.trim());
  const allOf = () => { list = day.today; localStorage.setItem(LIST, list); };
  $effect(() => { if (night && day.draft.text.trim()) untrack(allOf); }); // half typed when it gets eight: the field and its words stay
  const CARDS = [{ id: "now", label: "What is now" }, { id: "things", label: "Things to do" }, { id: "habits", label: "Every day", col: 1 }, { id: "did", label: "Done today", col: 1 }, { id: "countdown", label: "Countdown ticket", col: 1 }, { id: "pc", label: "This PC", col: 1 }];

  // "The whole day": the schedule beside the list, so a to-do can go into it. Another day always shows it.
  const WHOLE = "overview.whole";
  let whole = $state(localStorage.getItem(WHOLE) === "1");
  function setWhole() {
    whole = !whole;
    whole ? localStorage.setItem(WHOLE, "1") : localStorage.removeItem(WHOLE);
  }
  const cal = $derived(pageOn("/calendar"));
  const hours = $derived(cal && (whole || !here)); // the schedule has the right column then, and all cards stand in the left one
  function pick(date: string) { day.pick(date); }
</script>

<Hello date={day.date} today={day.today} bind:open={strip}>
  {#if !here}<button class="quiet" onclick={() => { pick(day.today); strip = false; }}>Back to today</button>
  {:else}
    {#if !low}<button class="quiet" aria-expanded={helped} onclick={() => (helped = !helped)}>Help with today</button>{/if}
    {#if paper && pageOn("/updates")}<a class="quiet" href="/updates">Updates, {paper} min</a>{/if}
    {#if !low}<span class="edit"><EditCards page="overview" /></span>{/if}
  {/if}
</Hello>

{#if strip}<div class="strip"><WeekStrip date={day.date} today={day.today} onpick={pick} /></div>{/if}
{#if helped && here && !low}<div class="strip"><DayHelp asks={!isOff(AREAS, prefs.hidden, "/jarvis")} onlighter={() => { helped = false; lows.set(day.today, true); }} /></div>{/if}
{#if here && !low && !night && !editing && !onPhone()}<PutAway />{/if}
{#if problem || lows.problem}<p class="problem" role="alert">{problem || lows.problem}</p>{/if}

{#snippet card(id: string)}
  {#if id === "now"}{#if here}<Now {whole} {night} onwhole={cal ? setWhole : undefined} />{/if}
  {:else if id === "things"}{#if calm}<Tonight reset={sum?.reset_left} onwhole={allOf} />{:else}<Things reset={sum?.reset_left} />{/if}
  {:else if id === "did"}{#if late && here}<Did {sum} />{/if}
  {:else if id === "habits"}{#if !calm}<EveryDay />{/if}
  {:else if id === "pc"}{#if pageOn("/pc/activity")}<Pc />{/if}
  {:else}<Countdown />{/if}
{/snippet}
{#snippet sched()}<div class="sched" in:fade={{ duration: 160, delay: 60 }}><Schedule day={parse(day.date)} /></div>{/snippet}

{#if low}<LowDay today={day.today} />
{:else}
  <div class="two"><Cards group="overview" cards={CARDS} {card} cols={2} beside={hours ? sched : undefined} /></div>
  {#if here}
    <button class="moreb pane rise" style="--d: 210ms" aria-expanded={more} hidden={editing} onclick={() => (more = !more)}>{more ? "Less" : "More"}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 6.5L8 10l3.5-3.5" /></svg></button>
    {#if more || editing}<div><More {sum} today={day.today} /></div>{/if}
  {/if}
{/if}

<style>
  .quiet { display: inline-flex; align-items: center; min-height: 28px; padding: 0; font-size: 13px; font-weight: 600; color: var(--accent); text-decoration: none; }
  @media (hover: hover) and (pointer: fine) { .quiet:hover { text-decoration: underline; text-underline-offset: 3px; } }
  .strip { margin-bottom: 16px; }
  .problem { margin: 0 0 12px; color: var(--bad); font-size: 13px; }
  .two { --cols: minmax(0, 1.22fr) minmax(0, 1fr); }
  .edit { margin-left: auto; }
  .moreb[hidden] { visibility: hidden; display: flex; }
  .sched { display: flex; height: clamp(440px, calc(100vh - 236px), 860px); }
  .sched > :global(*) { flex: 1; min-width: 0; min-height: 100%; }
  .moreb { display: flex; align-items: center; gap: 6px; min-height: 40px; margin: 14px auto; padding: 6px 16px; border-radius: 999px; font-weight: 600; color: var(--ink-soft); transition: background-color 150ms var(--ease-out); }
  .moreb svg { width: 15px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  .moreb[aria-expanded="true"] svg { transform: rotate(180deg); }
  @media (hover: hover) and (pointer: fine) { .moreb:hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .quiet, .moreb { min-height: 44px; }
    .sched { height: auto; }
  }
</style>
