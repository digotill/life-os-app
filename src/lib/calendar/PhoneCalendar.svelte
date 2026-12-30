<!-- Week and Month at phone size: seven columns are too thin there. Week is a list by day. Month is a grid of dots with the
     picked day's list under it. A tap on a row opens the event, + makes one on that day. -->
<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { addDays, daysBetween, midnight, mark, minutesInDay, monthRange, weekRange, nextFree, allDayOn, timedOn, timesOn, runs, toHHMM, ymd } from "../calendar-time";
  import type { Beside, Due } from "./beside.svelte";
  import type { GymPlan } from "./gymdays";
  import Mark from "./Mark.svelte";
  import { quietOn } from "./quiet";
  import { newDraft, toDraft, type CalendarStore, type Ev } from "./store.svelte";
  import EventPopover, { type Draft } from "./EventPopover.svelte";
  import TaskChip from "./TaskChip.svelte";
  import "./bar.css";
  import Skeleton from "$lib/ui/Skeleton.svelte";

  let {
    cal,
    beside,
    month,
    day = $bindable(),
    clock,
    draft = $bindable(null),
    onday,
    ontodo,
  }: { cal: CalendarStore; beside: Beside; month: boolean; day: Date; clock: Date; draft?: Draft | null; onday: (d: Date) => void; ontodo: (t: Due, d: Date, el: Element) => void } = $props();

  const fmt = (d: Date, o: Intl.DateTimeFormatOptions) => fmtDate(d, o);
  const long = (d: Date) => fmt(d, { weekday: "long", day: "numeric", month: "long" });
  const today = $derived(midnight(clock));
  const shown = $derived.by(() => {
    const [from, to] = month ? monthRange(day) : weekRange(day);
    return Array.from({ length: daysBetween(from, to) }, (_, i) => addDays(from, i));
  });

  // A long period or a timed repeat has its band's colour, as on the laptop.
  const toneOf = $derived(new Map(runs(cal.events).filter((r) => r.band).flatMap((r) => r.events.map((e) => [e.id, r.tone] as const))));
  const colorOf = (ev: Ev) => toneOf.get(ev.id) ?? cal.tint(ev);
  /** One line of a day: an event, the gym plan, or a to-do. What has a time stands in its order; a to-do without one comes last. */
  type Row = { id: string; at: string; s: number; color: string } & ({ ev: Ev } | { gym: GymPlan } | { due: Due });
  function rowsOf(d: Date): Row[] {
    const all = allDayOn(beside.events, d).map((ev): Row => ({ id: ev.id, ev, s: -1, color: colorOf(ev), at: ev.calendar_id === "people" || mark(ev.title).kind === "birthday" ? "" : ev.all_day ? "All day" : timesOn(ev, d).short }));
    const timed = [
      ...timedOn(beside.events, d).map((ev): Row => ({ id: ev.id, ev, s: ev.s, color: colorOf(ev), at: timesOn(ev, d).short })),
      ...beside.gymOn(d).map((gym): Row => ({ id: `gym:${gym.name}`, gym, s: gym.at ?? -0.5, color: "var(--ring-3)", at: gym.at === null ? "" : toHHMM(gym.at) })),
      ...beside.dueOn(d).map((due): Row => ({ id: due.key, due, s: due.time?.s ?? 9999, color: "var(--todo, var(--accent))", at: due.time ? toHHMM(due.time.s) : "" })),
    ].sort((a, b) => a.s - b.s);
    return [...all, ...timed];
  }
  const things = (n: number) => `${n} ${n === 1 ? "thing" : "things"}`;

  // ---- The popover ----

  let draftKey = $state(0);
  let by: Element | null = null; // the event that was pressed
  function open(ev: Ev, el: Element) {
    if (cal.openPerson(ev, el) || ev.id.startsWith("tmp-")) return; // a tmp- one is still saving
    draftKey++;
    by = el;
    draft = toDraft(ev);
  }
  function fresh(d: Date) {
    const to = cal.newCal();
    if (!to) return cal.cantNew();
    const [s, e] = nextFree(timedOn(cal.events, d), daysBetween(d, clock) ? 9 * 60 : minutesInDay(clock, d));
    draftKey++;
    by = null;
    draft = newDraft(to.id, d, s, e);
  }
  /** + New in the page head: on the picked day in Month, today in this week, else the week's first day. */
  export function newNow() {
    fresh(month ? day : (shown.find((d) => !daysBetween(d, clock)) ?? shown[0]));
  }
  async function save(d: Draft, gone = false) {
    if (!gone) draft = null;
    const old = !!d.id && cal.events.some((x) => x.id === d.id);
    const saved = await cal.save(d);
    if (saved && !shown.some((x) => !daysBetween(x, d.date))) cal.say(`${old ? "Moved" : "Added"} to ${long(d.date)}.`);
    return saved;
  }
</script>

<svelte:window
  onkeydown={(e) => e.key === "Escape" && draft && (draft = null)}
  onpointerdown={(e) => draft && !(e.target as HTMLElement).closest(".popwrap, .ev, .add, .cal-new, .selmenu") && (draft = null)}
/>

{#snippet list(d: Date, rows: Row[])}
  <ul>
    {#each rows as r (r.id)}
      {#if "due" in r}
        <li class="todo">{#if r.at}<span class="at">{r.at}</span>{/if}<TaskChip due={r.due} {beside} wrap onopen={(el) => ontodo(r.due, d, el)} /></li>
      {:else if "gym" in r}
        <li><a class="ev gym" class:past={r.gym.done} href="/fitness"><span class="at">{r.at || "Gym"}</span><Mark is={r.gym.done ? "done" : "gym"} /><i class="what">{r.gym.name}</i></a></li>
      {:else}
        <li>
          <button class="ev planned" class:past={!r.ev.all_day && new Date(r.ev.end) < clock} style:--cal={r.color} onclick={(e) => open(r.ev, e.currentTarget)}>
            {#if r.at}<span class="at">{r.at}</span>{:else}<Mark is="cake" />{/if}
            <span class="what">{mark(r.ev.title).name}{#if !r.at}'s birthday{/if}</span>
          </button>
        </li>
      {/if}
    {/each}
  </ul>
{/snippet}

{#snippet quietNames(d: Date)}
  {#each quietOn(beside.quiet, d) as q (q.key)}<i class="qname serif-i" style:--tone={q.tone}>{q.name}</i>{/each}
{/snippet}

{#snippet head(d: Date, note: string)}
  <header>
    <button class="name" class:today={!daysBetween(d, clock)} onclick={() => onday(d)} aria-label="Open {long(d)}">
      {#if month}{long(d)}{:else}{fmt(d, { weekday: "short" })} <span class="num">{d.getDate()}</span>{/if}
    </button>
    <span class="none">{note}</span>
    <button class="add" aria-label="New event on {long(d)}" onclick={() => fresh(d)}>
      <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M6 2v8M2 6h8" /></svg>
    </button>
  </header>
{/snippet}

{#if month}
  <div class="dows" aria-hidden="true">{#each shown.slice(0, 7) as d (d.getTime())}<span>{fmt(d, { weekday: "short" }).slice(0, 2)}</span>{/each}</div>
  <div class="cells">
    {#each shown as d (d.getTime())}
      {@const rows = rowsOf(d)}
      {@const dots = rows.filter((r) => !("due" in r))}
      {@const q = quietOn(beside.quiet, d)[0]}
      <button
        class="cell"
        class:q
        class:stretch={q}
        class:a={q && +q.from === +d}
        class:b={q && +q.to === +addDays(d, 1)}
        style:--tone={q?.tone}
        class:out={d.getMonth() !== day.getMonth()}
        class:today={!daysBetween(d, clock)}
        aria-pressed={!daysBetween(d, day)}
        aria-label="{long(d)}{q ? `, ${q.name}` : ""}, {things(rows.length)}"
        onclick={() => (day = midnight(d))}
      >
        <span class="num">{d.getDate()}</span>
        <span class="dots">
          {#each dots.slice(0, 3) as r (r.id)}<i style:--cal={r.color}></i>{/each}
          {#if dots.length < 3 && dots.length < rows.length}<i class="task"></i>{/if}
        </span>
      </button>
    {/each}
  </div>
  {@const rows = rowsOf(day)}
  <section class="card day" data-day={ymd(day)} class:q={quietOn(beside.quiet, day).length} style:--tone={quietOn(beside.quiet, day)[0]?.tone}>
    {@render head(day, rows.length || cal.phase === "loading" ? "" : "Nothing planned")}
    {@render quietNames(day)}
    {@render list(day, rows)}
  </section>
{:else if cal.phase === "loading"}
  <section class="card day"><Skeleton id="cal.phone" lines={6} h={260} /></section>
{:else}
  <div class="week">
    {#each shown as d (ymd(d))}
      {@const rows = rowsOf(d)}
      {@const quiet = quietOn(beside.quiet, d)}
      {@const gone = d < today}
      <!-- A day gone by is one line: what is left of the week comes first. -->
      <section class="card day" data-day={ymd(d)} class:gone class:q={quiet.length} style:--tone={quiet[0]?.tone}>
        {@render head(d, !rows.length ? "Nothing planned" : gone ? things(rows.length) : "")}
        {#if !gone}{@render quietNames(d)}{@render list(d, rows)}{/if}
      </section>
    {/each}
  </div>
{/if}

<!-- One keyed list, not #if and #key inside each other: only so does the card move in and out. -->
{#each draft && cal.phase === "ready" ? [draftKey] : [] as k (k)}
  <EventPopover
    bind:draft={() => draft!, (d) => (draft = d)}
    calendars={cal.calendars}
    readOnly={!!draft?.id && !cal.calendars.find((c) => c.id === draft!.calendar_id)?.writable}
    top={0}
    by={() => by}
    {cal}
    onsave={save}
    ondelete={(how) => {
      const ev = cal.events.find((x) => x.id === draft!.id);
      draft = null;
      if (ev) cal.remove(ev, how);
    }}
    oncancel={() => (draft = null)}
  />
{/each}

<style>
  .week { display: grid; gap: 10px; }
  .day { padding: 4px 8px 6px 12px; min-width: 0; }
  /* A quiet period colours its days, and says its name there. */
  .day.q { background: linear-gradient(color-mix(in oklab, var(--tone) var(--stretch), transparent) 0 0), var(--card); }
  .qname { display: inline-block; margin: -4px 12px 4px 2px; font-size: 20px; line-height: 1.2; color: color-mix(in oklab, var(--tone) 55%, var(--ink)); }
  .gone { opacity: 0.8; } /* 0.6 left its small text at 2.2:1 */
  header { display: flex; align-items: center; gap: 10px; }
  .name { min-height: 44px; padding: 0 2px; font-size: 15px; font-weight: 700; text-align: left; }
  .name .num { font-variant-numeric: tabular-nums; }
  .name.today { color: var(--accent); }
  .none { flex: 1; min-width: 0; font-size: 13px; color: var(--ink-faint); }
  .add { flex: none; width: 44px; height: 44px; display: grid; place-items: center; border-radius: 50%; color: var(--accent); transition: transform 160ms var(--ease-out); }
  .add:active { transform: scale(0.92); }
  .add svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }

  ul { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: minmax(0, 1fr); gap: 4px; }
  ul:empty { display: none; }
  .ev {
    display: flex; align-items: center; gap: 10px; width: 100%; min-height: 44px; padding: 6px 10px; text-align: left;
    border-radius: 14px;
    transition: transform 160ms var(--ease-out);
  }
  .ev:active { transform: scale(0.98); }
  .ev.past { opacity: 0.7; }
  .at { flex: none; width: 58px; font-size: 13px; line-height: 1.15; font-weight: 600; font-variant-numeric: tabular-nums; }
  .what { flex: 1; min-width: 0; font-size: 15px; font-weight: 600; line-height: 1.25; overflow-wrap: anywhere; }
  .ev > :global(.mark) { font-size: 16px; }
  .ev.gym { background: none; border: 1.5px dashed color-mix(in oklab, var(--ring-3) 60%, var(--glass-solid)); color: var(--ink); text-decoration: none; }
  .todo { display: flex; align-items: center; gap: 8px; }
  .todo .at { padding-left: 10px; }
  .todo :global(.task) { flex: 1; }
  .todo :global(.task) { --box: 44px; min-height: 44px; margin: 0; border-radius: 14px; font-size: 14px; }
  .todo :global(.tick svg) { width: 18px; height: 18px; border-radius: 50%; }

  .dows, .cells { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 2px; }
  .dows span { text-align: center; font-size: 11px; font-weight: 600; color: var(--ink-faint); padding-bottom: 4px; }
  .cells { margin-bottom: 12px; }
  .cell { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 3px; min-height: 48px; border-radius: 16px; }
  .cell.q { border-radius: 0; }
  .cell.q.a { border-top-left-radius: 16px; border-bottom-left-radius: 16px; }
  .cell.q.b { border-top-right-radius: 16px; border-bottom-right-radius: 16px; }
  .cell .num { font-size: 14px; font-weight: 600; font-variant-numeric: tabular-nums; }
  .cell.out { opacity: 0.55; }
  .cell.today { box-shadow: inset 0 0 0 1.5px var(--accent); }
  .cell[aria-pressed="true"] { background: var(--accent); color: var(--accent-ink); border-radius: 16px; }
  .dots { display: flex; gap: 3px; height: 6px; }
  .dots i { width: 6px; height: 6px; border-radius: 50%; background: var(--cal); }
  .dots i.task { background: none; box-shadow: inset 0 0 0 1.5px var(--todo, var(--accent)); }
  .cell[aria-pressed="true"] .dots i { background: var(--accent-ink); }
  .cell[aria-pressed="true"] .dots i.task { background: none; box-shadow: inset 0 0 0 1.5px var(--accent-ink); }
</style>
