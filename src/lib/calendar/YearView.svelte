<!-- Twelve months at once, and only what a year is planned by: periods and trips fill their days, a birthday is a gold day, a project's last day
     a ring. Under them the periods, the word of the year and the projects that end. A press on a day opens it; on a phone a press on a month
     opens the month. -->
<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { untrack } from "svelte";
  import { staged } from "$lib/stage.svelte";
  import { phone } from "$lib/phone";
  import { runs, addDays, addMonths, daysBetween } from "../calendar-time";
  import { year as readYear, saveYear } from "$lib/plan";
  import { entries } from "$lib/projects";
  import { dueOf, over } from "$lib/projects/logic";
  import { ymd, parse, monthCells, when, finished } from "$lib/plan-logic";
  import { saving } from "$lib/run";
  import type { Beside } from "./beside.svelte";
  import Mark from "./Mark.svelte";
  import Periods from "./Periods.svelte";
  import { quietOn } from "./quiet";
  import type { CalendarStore, Ev } from "./store.svelte";
  import { tip } from "$lib/viz/tip";
  import "./bar.css";

  let { cal, beside, start, day, whole = $bindable(), clock, gate, onday, onmonth }: {
    cal: CalendarStore; beside: Beside; start: Date; day: Date; whole: boolean; clock: Date; gate: boolean; onday: (d: Date) => void; onmonth: (d: Date) => void;
  } = $props();

  const today = $derived(ymd(clock));
  const end = $derived(addMonths(start, 12));
  // The word and note are a calendar year's: the shown one, or the one the twelve months start in.
  const y = $derived(whole ? start.getFullYear() : start <= clock && end > clock ? clock.getFullYear() : start.getFullYear());
  let ends = $state.raw<{ file: string; title: string; by: string; done: boolean }[]>([]);
  let word = $state("");
  let note = $state("");
  // The year file as it was read or last saved: its text, so an unchanged blur does not write, and its mtime.
  let file = { saved: "", since: 0 };
  let problem = $state("");
  let lit = $state<string | null>(null); // the key of the period whose days are lit

  async function load() {
    const want = y;
    try {
      await queue; // a word still on its way to the file is read back with it
      const [g, v] = await Promise.all([Promise.all([entries("projects"), entries("work")]), readYear(want)]);
      if (want !== y) return;
      ends = g.flat().filter(dueOf).map((e) => ({ file: e.file, title: e.title, by: dueOf(e), done: over(e) }));
      [word, note] = [v.word, v.note];
      file = { saved: JSON.stringify({ word: v.word, note: v.note }), since: v.mtime };
      problem = "";
    } catch (e) { problem = String(e); }
  }
  $effect(() => { y; untrack(load); });
  $effect(() => { start; lit = null; });

  // Saves run one at a time: a second blur while the first save is in flight would send a stale `since`.
  let queue: Promise<unknown> = Promise.resolve();
  // The text and its year are taken now: by its turn the page may show another year.
  function save() {
    const at = y, v = { word, note }, f = file;
    queue = saving(queue.then(async () => {
      if (JSON.stringify(v) === f.saved) return;
      try { f.since = await saveYear(at, v, f.since); f.saved = JSON.stringify(v); problem = ""; } catch (e) { problem = String(e); return false; }
    }));
  }

  const birthdays = $derived(runs(beside.events).filter((r) => r.kind === "birthday" && r.to > start && r.from < end));
  const daysIn = (r: { from: Date; to: Date }) => Array.from({ length: Math.min(400, daysBetween(r.from, r.to)) }, (_, i) => ymd(addDays(r.from, i)));
  const born = $derived(Map.groupBy(birthdays.flatMap((r) => daysIn(r).map((d) => ({ d, ev: r.events[0] }))), (x) => x.d));
  /** A press on a gold day opens its birthday. Two of them, or one that is an event, stand on the day. */
  function openDay(d: string, el: Element) {
    const b = born.get(d) ?? [], go = () => onday(parse(d));
    if (b.length !== 1 || !cal.openPerson(b[0].ev, el, go)) go();
  }
  const age = (r: { events: Ev[] }) => (r.events[0].turning ? ` · turns ${r.events[0].turning}` : "");

  // What each day holds, for its label: periods, birthdays and deadlines. Plain events stand in the other views.
  const names = $derived.by(() => {
    const m = new Map<string, string[]>();
    const add = (d: string, n: string) => m.set(d, [...(m.get(d) ?? []), n]);
    for (const q of beside.quiet) for (const d of daysIn(q)) add(d, q.name);
    for (const r of birthdays) for (const d of daysIn(r)) add(d, `${r.name}'s birthday${age(r)}`);
    for (const g of due) add(g.by, g.title);
    return m;
  });
  const litDays = $derived(new Set(beside.quiet.filter((q) => q.key === lit).flatMap(daysIn)));
  const due = $derived(ends.filter((g) => g.by >= ymd(start) && g.by < ymd(end)).sort((a, b) => a.by.localeCompare(b.by)));
  const deadlines = $derived(new Set(due.map((g) => g.by)));
  const mon = (d: Date) => fmtDate(d, { month: "short", year: "numeric" });

  // svelte-ignore state_referenced_locally
  const stage = staged(() => 12, Math.max(4, (day.getFullYear() - start.getFullYear()) * 12 + day.getMonth() - start.getMonth() + 1), 2); // the first row at once and all to the picked month, as Month shrinks into it; the rest over the next frames
  const months = $derived(Array.from({ length: 12 }, (_, i) => addMonths(start, i)).map((d) => {
    const to = addMonths(d, 1);
    return { d, cells: monthCells(d.getFullYear(), d.getMonth()).flat(), quiet: beside.quiet.filter((q) => q.from < to && q.to > d), born: birthdays.filter((r) => r.from >= d && r.from < to) };
  }));
  const long = (d: string) => fmtDate(parse(d), { weekday: "long", day: "numeric", month: "long" });
  /** The colour of a day, and whether its period starts or ends there. A month's own first and last day end it too. */
  function tint(d: string) {
    const at = parse(d), q = quietOn(beside.quiet, at)[0];
    if (!q) return null;
    const next = addDays(at, 1), last = addDays(at, -1);
    return { tone: q.tone, a: +q.from === +at || at.getDate() === 1 || quietOn(beside.quiet, last)[0] !== q, b: +q.to === +next || next.getDate() === 1 || quietOn(beside.quiet, next)[0] !== q };
  }

  let periods = $state<Periods>();
  export const unlight = () => periods?.close();
</script>

{#if problem}<p class="problem" role="alert">{problem}{#if problem.includes("Changed on disk")} <button class="btn sm" onclick={load}>Reload</button>{/if}</p>{/if}

<div class="year" class:lighting={lit}>
  <div class="card months" data-turn>
    {#each months.slice(0, stage.n) as { d: first, cells, quiet, born: folk }, m (first.getTime())}
      <section class="month" data-month={ymd(first).slice(0, 7)}>
        <h2 inert={phone.current}><button class="mname" aria-label="Open {fmtDate(first, { month: "long", year: "numeric" })}" onclick={() => onmonth(first)}>{fmtDate(first, { month: "long" })}{#if !whole && (m === 0 || first.getMonth() === 0)}{" "}<span class="serif-i">{first.getFullYear()}</span>{/if}</button></h2>
        <div class="grid" inert={phone.current}><!-- the whole month is one button there -->
          {#each cells as d, i (d ?? i)}
            {#if d}
              {@const has = names.get(d)}
              {@const q = tint(d)}
              <button
                class="day"
                class:busy={has}
                class:q
                class:stretch={q}
                class:a={q?.a}
                class:b={q?.b}
                class:now={d === today}
                class:past={d < today}
                class:dead={deadlines.has(d)}
                class:bday={born.has(d)}
                class:lit={litDays.has(d)}
                style:--tone={q?.tone}
                data-day={d}
                aria-label="{long(d)}{has ? `, ${has.join(', ')}` : ''}"
                use:tip={has?.join(" · ") ?? ""}
                onclick={(e) => openDay(d, e.currentTarget)}><span>{parse(d).getDate()}</span></button
              >
            {:else}<span></span>{/if}
          {/each}
        </div>
        <p class="names" inert={phone.current}>
          {#each quiet as q (q.key)}<i class="serif-i" style:--tone={q.tone}>{q.name}</i>{/each}
          {#each folk as r (r.key)}<button class="serif-i" style:--tone="var(--born, var(--gold))" aria-label="{r.name}'s birthday" onclick={(e) => { if (!cal.openPerson(r.events[0], e.currentTarget)) onday(r.from); }}><Mark is="cake" />{r.name}</button>{/each}
        </p>
        {#if phone.current}<button class="open" aria-label="Open {fmtDate(first, { month: "long", year: "numeric" })}" onclick={() => onmonth(first)}></button>{/if}
      </section>
    {/each}
  </div>

  <button class="btn sm mode" aria-pressed={whole} onclick={() => (whole = !whole)}>January to December</button>

  <Periods bind:this={periods} bind:lit {cal} {beside} from={today >= ymd(start) && today < ymd(end) ? today : ymd(start)} to={ymd(end)} {gate} {onday} />

  <div class="side">
    <section class="card panel">
      <h2>Word of the year</h2>
      <input class="field word serif" bind:value={word} onblur={save} placeholder="One word" aria-label="Word of the year" />
      <textarea class="field" bind:value={note} onblur={save} rows="2" placeholder="What it is about" aria-label="Note for the year"></textarea>
    </section>

    <section class="card panel">
      <h2>Deadlines</h2>
      {#each due as g (g.file)}
        <button class="row" onclick={() => onday(parse(g.by))}>
          <span class="ring" aria-hidden="true"></span>
          <span class="name">{g.title}</span>
          <span class="dates">{when(g.by, today)}{g.done ? " · finished" : ""}</span>
        </button>
      {:else}
        <p class="empty">No project ends {whole ? `in ${start.getFullYear()}` : `from ${mon(start)} to ${mon(addMonths(end, -1))}`}. Give a project a date to see it here.</p>
      {/each}
    </section>
  </div>
</div>

<style>
  .year { container-type: inline-size; display: grid; grid-template-columns: minmax(0, 1fr); gap: 18px; }
  h2 { margin: 0 0 8px; font-size: 17px; font-weight: 700; }

  /* 4, 3 or 2 beside each other: twelve months then always fill their rows. */
  .months { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px 24px; padding: 16px 20px 14px; }
  @container (min-width: 600px) { .months { grid-template-columns: repeat(3, minmax(0, 1fr)); } }
  @container (min-width: 880px) { .months { grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 16px 34px; padding: 18px 26px 16px; } }
  @container (min-width: 1700px) { .months { grid-template-columns: repeat(6, minmax(0, 1fr)); } }
  .month { position: relative; min-width: 0; }
  .month h2 { margin: 0 0 4px; font-size: 19px; white-space: nowrap; }
  .mname { padding: 2px 8px; margin-left: -4px; border-radius: 999px; font: inherit; }
  .mname .serif-i { font-size: 1.1em; line-height: 0; color: var(--accent); }
  .grid { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); row-gap: 2px; }
  .day {
    position: relative; min-width: 0; height: 32px; padding: 0; display: grid; place-items: center;
    font-size: 13px; font-variant-numeric: tabular-nums; color: var(--ink-soft);
    transition: opacity 150ms var(--ease-out);
  }
  .day span { width: 28px; height: 28px; display: grid; place-items: center; border-radius: 50%; transition: background-color 150ms var(--ease-out), transform 120ms var(--ease-out); }
  .day:active span { transform: scale(0.92); }
  .day.busy { color: var(--ink); font-weight: 600; }
  .day.a { border-top-left-radius: 11px; border-bottom-left-radius: 11px; }
  .day.b { border-top-right-radius: 11px; border-bottom-right-radius: 11px; }
  .day.bday span { background: color-mix(in oklab, var(--born, var(--gold)) var(--planned), var(--card)); }
  .day.dead span { box-shadow: inset 0 0 0 1.5px var(--accent); }
  .day.now span { background: var(--accent); color: var(--accent-ink); font-weight: 700; }
  .day.past:not(.now, .lit) span { opacity: 0.75; }
  .lighting .day.q:not(.lit) { background-color: color-mix(in oklab, var(--tone) 9%, transparent); }
  .lighting .day.lit { background-color: color-mix(in oklab, var(--tone) 45%, transparent); }
  @media (hover: hover) and (pointer: fine) { .day:not(.now):hover span, .mname:hover { background: var(--hover); } .names button:hover { text-decoration: underline; text-underline-offset: 3px; } }
  .names { display: flex; flex-wrap: wrap; align-content: flex-start; gap: 0 14px; min-height: 24px; margin: 4px 0 0 4px; }
  .names > * { padding: 0; display: inline-flex; align-items: center; gap: 3px; font-size: 16.5px; line-height: 1.25; color: color-mix(in oklab, var(--tone) 55%, var(--ink)); }

  .mode { justify-self: end; margin-top: -6px; }
  .mode[aria-pressed="true"] { background: var(--soft); box-shadow: inset 0 0 0 1px var(--accent); }

  .side { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 12px; align-items: start; }
  .panel { padding: 14px 16px; }
  .word, textarea { width: 100%; }
  .word { font-size: 22px; margin-bottom: 6px; }
  textarea { font-size: 14px; }
  .row {
    width: 100%; min-height: 28px; padding: 3px 6px; margin: 0 -6px; box-sizing: content-box;
    display: flex; flex-wrap: wrap; align-items: center; gap: 0 8px; text-align: left; border-radius: 8px;
    font-size: 14px;
    transition: background-color 150ms var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) { .row:hover { background: var(--hover); } }
  .ring { flex: none; width: 10px; height: 10px; border-radius: 50%; box-shadow: inset 0 0 0 1.5px var(--accent); }
  .name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .dates { order: 1; flex: 0 0 100%; padding-left: 18px; font-size: 12px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .empty { margin: 0; color: var(--ink-soft); font-size: 13px; }
  .problem { margin: 0 0 4px; color: var(--accent); font-size: 12.5px; }
  @media (max-width: 720px) {
    textarea, .mode { min-height: 44px; }
    .word { font-size: 22px !important; } /* a title, not one of the 16 px fields */
    .months { gap: 14px 12px; padding: 12px 10px; }
    .month h2 { font-size: 16px; }
    .day { height: 24px; font-size: 11px; }
    .day span { width: 22px; height: 22px; }
    .names > * { font-size: 15px; }
    .open { position: absolute; inset: 0; border-radius: 14px; }
    .side { grid-template-columns: minmax(0, 1fr); }
    .row { min-height: 44px; }
  }
</style>
