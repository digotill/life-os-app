<!-- The week that ends on `sunday`, filled by itself from what the app already keeps. Each large number has a fact under it. It never scolds and never praises. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { fmtDate, fmtTime } from "$lib/fmt";
  import { invoke } from "@tauri-apps/api/core";
  import { plus, parse } from "$lib/plan-logic";
  import { mark } from "$lib/calendar-time";
  import { withBirthdays } from "$lib/life/life-logic";
  import { remember } from "$lib/remember";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { dayLook, todos, goals, habitTicks, focusLog } from "$lib/plan";
  import { readDay } from "$lib/today";
  import { readSessions } from "$lib/gym/gym";
  import { journalList } from "$lib/mind/mind";
  import { all as moneyAll } from "$lib/money/money";
  import { list as history } from "$lib/media/history-api";
  import { people } from "$lib/life/life";
  import { photosCached, url } from "$lib/media/library";
  import { pageOn, shownCalendars } from "$lib/overview/overview";
  import { facts, split, nextEvents, nextRange, weekPhoto, recapSunday, type Data } from "./recap-logic";

  let { sunday, children }: { sunday: string; children?: Snippet } = $props();

  type Ev = { title: string; start: string; end: string; all_day: boolean };
  // `week` is the Sunday the data belongs to: the old week stays on screen until the new one is all here.
  type Next = { week: string; events: { title: string; day: string; start: string; all_day: boolean }[]; failed: boolean };
  type Got = { week: string; data: Data; photo: string } | null;
  const kept: { got?: Got; next?: Next | null } = remember("recap", (): { got: Got; next: Next | null } => ({ got, next }));
  let got = $state<Got>(kept.got ?? null);
  let next = $state<Next | null>(kept.next ?? null);
  let partial = $state(false);

  async function load(s: string) {
    let failed = false;
    const or = <T,>(p: Promise<T>, d: T) => p.catch(() => ((failed = true), d));
    const mon = plus(s, -6);
    const [sessions, ticks, todoList, days, looks, goalList, focus, journal, txs, watched, read, played, who, photos] = await Promise.all([
      or(readSessions(), []), or(habitTicks(plus(mon, -7), s), {}), or(todos(), []),
      or(Promise.all(Array.from({ length: 7 }, (_, i) => readDay(plus(mon, i)))), []),
      or(Promise.all(Array.from({ length: 7 }, (_, i) => dayLook(plus(mon, i)))), []),
      or(goals(), []), or(focusLog(), []), or(journalList(mon), []), or(moneyAll(), []),
      or(history("watched"), []), or(history("read"), []), or(history("played"), []), or(people(), []),
      // The saved scan only: hiding a photo takes it out of this file, so a Private one can not show.
      // shortcut: photos newer than the last visit to Photos are not in it; scan here if that bites.
      photosCached().catch(() => null),
    ]);
    if (s !== sunday) return;
    const photo = weekPhoto(photos?.library ?? [], s);
    got = { week: s, photo: photo ? url(photo.thumb) : "", data: { sessions, ticks, todos: todoList, tops: days.flatMap((d, i) => d.top.map((t) => ({ ...t, date: plus(mon, i) }))), logs: looks.flatMap((l, i) => (l.done ? [{ date: plus(mon, i), done: l.done }] : [])), steps: goalList.flatMap((g) => g.steps), focus, journal, txs, watched, read, played, people: who } };
    partial = failed;
  }
  /** The calendar can be slow, so it has its own place and comes when it comes. */
  async function loadNext(s: string) {
    let failed = false;
    const events = !pageOn("/calendar") ? [] : shownCalendars().then((calendars) => invoke<Ev[]>("calendar_events", { calendars, ...nextRange(s) }))
      .catch((e) => { failed = String(e) !== "not set up"; return [] as Ev[]; });
    // Birthdays live in people.md, so they show with or without a calendar.
    const [list, who] = await Promise.all([events, people().catch(() => [])]);
    if (s === sunday) next = { week: s, events: nextEvents(withBirthdays(list, who, +plus(s, 1).slice(0, 4), +plus(s, 7).slice(0, 4)), s), failed };
  }
  $effect(() => { const s = sunday; load(s); loadNext(s); });
  $effect(() => {
    const f = () => { load(sunday); loadNext(sunday); };
    window.addEventListener("focus", f);
    return () => window.removeEventListener("focus", f);
  });

  const day = (d: string, o: Intl.DateTimeFormatOptions) => fmtDate(parse(d), o);
  const all = $derived(got ? facts(got.data, got.week) : null);
  const shown = $derived(all && split(all));
  const span = $derived.by(() => {
    const a = plus(sunday, -6);
    return `${day(a, a.slice(0, 7) === sunday.slice(0, 7) ? { day: "numeric" } : { day: "numeric", month: "long" })} to ${day(sunday, { day: "numeric", month: "long" })}`;
  });
  const coming = $derived(sunday >= recapSunday(new Date()) ? "Next week" : "The week after");
</script>

<section class="recap rise" style="--d: 90ms" data-tell="Your week in numbers." aria-label="Your week, {span}">
  <h2>The week <span class="when">{span}</span></h2>
  {#if !shown || shown.big.length}
    <div class="big pane bare">
      {#if !shown}
        {#each [0, 1, 2] as i (i)}<div aria-hidden="true"><Skeleton stat /></div>{/each}
      {:else}
        {#each shown.big as f (f.key)}<div><b>{f.value}</b><span class="label">{f.label}</span><p>{f.line}</p></div>{/each}
      {/if}
    </div>
  {:else}<p class="none">Nothing is counted in this week.</p>{/if}
  <div class="rest pane bare">
    {#if !shown}<div aria-hidden="true"><Skeleton /></div>
    {:else if shown.small.length}
      <div>
        <h3>Also this week</h3>
        <ul>
          {#each shown.small as f (f.key)}<li><b>{f.value}</b> {f.label}</li>{/each}
        </ul>
      </div>
    {/if}
    <!-- Always here, so the calendar's late answer moves nothing. -->
    <div class="coming" data-tell="What the next week brings.">
      <h3>{coming}</h3>
      {#if next}
        {#each next.events as e (e.start + e.title)}
          {@const m = mark(e.title)}
          <p><span>{day(e.day, { weekday: "short" })}{e.all_day ? "" : ` ${fmtTime(new Date(e.start), { hour: "2-digit", minute: "2-digit" })}`}</span><b>{m.name}{m.kind === "birthday" ? "'s birthday" : ""}</b></p>
        {:else}
          <p class="none">{next.failed ? "The calendar did not answer." : "Nothing planned."}</p>
        {/each}
      {:else}<Skeleton id="recap-next" h={84} />{/if}
    </div>
    {@render children?.()}
    {#if got?.photo}<img src={got.photo} alt="From this week" onerror={() => got && (got.photo = "")} />{/if}
  </div>
  {#if partial}<p class="note">Some of the week could not be read.</p>{/if}
</section>

<style>
  .recap { margin-top: 34px; padding-top: 22px; border-top: 1px solid var(--card-line); }
  h2 { margin: 0 0 14px; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; }
  .when { margin-left: 8px; font-size: 15.5px; font-weight: 400; letter-spacing: 0; color: var(--ink-soft); }
  .big { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px 36px; min-height: 126px; }
  .big b { display: block; font-family: var(--serif); font-style: italic; font-weight: 400; font-size: 60px; line-height: 1.05; font-size-adjust: none; font-variant-numeric: tabular-nums; color: var(--accent); }
  .label { font-weight: 600; font-size: 17px; }
  .big p { margin: 2px 0 0; color: var(--ink-soft); overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .rest { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(260px, 100%), 1fr)); gap: 22px 36px; margin-top: 22px; min-height: 150px; align-items: start; }
  .rest > :global(div) { min-width: 0; }
  .none { color: var(--ink-faint); }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; }
  ul b { font-variant-numeric: tabular-nums; }
  .rest :global(h3) { margin: 0 0 8px; font-size: 14.5px; font-weight: 600; color: var(--eyebrow); }
  .coming p { display: flex; gap: 10px; margin: 4px 0; white-space: nowrap; }
  .coming b { min-width: 0; overflow: hidden; text-overflow: ellipsis; font-weight: inherit; }
  .coming span { flex: none; width: 104px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  img { width: 100%; max-width: 280px; aspect-ratio: 3 / 2; object-fit: cover; border-radius: 16px; }
  .note { margin: 12px 0 0; font-size: 12px; color: var(--ink-faint); }
  @media (max-width: 720px) {
    /* The numbers side by side, without the line under each. */
    .big { gap: 10px; min-height: 90px; }
    .big p { display: none; }
    .big b { font-size: 44px; }
    .label { font-size: 14px; line-height: 1.25; }
    .rest { gap: 18px; min-height: 0; }
  }
</style>
