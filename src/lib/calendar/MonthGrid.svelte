<!-- Month view: one card with whole weeks, event chips per day, "3 more" when a day is full. A quiet period colours its days and says
     its name once a week. A night shift or another run with a clock time is one bar across its days. A day opens day view, its + a new event.
     A chip can be dragged to another day. -->
<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { portal } from "$lib/media/portal";
  import { parse } from "$lib/plan-logic";
  import { offerBack } from "$lib/undo.svelte";
  import { staged } from "$lib/stage.svelte";
  import { midnight, addDays, minutesInDay, nextFree, timedOn, perDay, daysBetween, monthRange, runs, barsIn, mark, spanLabel, instanceOn, ymd } from "../calendar-time";
  import type { Beside, Due } from "./beside.svelte";
  import { isStretch, quietOn } from "./quiet";
  import Mark from "./Mark.svelte";
  import TaskChip from "./TaskChip.svelte";
  import "./bar.css";
  import EventPopover, { type Draft } from "./EventPopover.svelte";
  import { fromDraft, newDraft, toDraft, type CalendarStore, type Ev } from "./store.svelte";

  let {
    cal,
    beside,
    day,
    clock,
    draft = $bindable(null),
    onday,
    ontodo,
  }: { cal: CalendarStore; beside: Beside; day: Date; clock: Date; draft?: Draft | null; onday: (d: Date) => void; ontodo: (t: Due, d: Date, el: Element) => void } = $props();

  const CHIP = 18; // chip height plus the gap under it
  const TOP = 28; // a cell's padding and date, above its first chip or bar
  const GAP = 0; // the weeks share their lines
  const ROW = TOP + 3 * CHIP + 5; // the least: two items and "+N more", so all weeks fit the laptop; past that the grid scrolls
  const POP = 340;

  const from = $derived(monthRange(day)[0]);
  const cells = $derived(Array.from({ length: daysBetween(...monthRange(day)) }, (_, i) => addDays(from, i)));
  const weeks = $derived(cells.length / 7);
  // svelte-ignore state_referenced_locally
  const stage = staged(() => weeks, Math.max(2, Math.floor(daysBetween(from, day) / 7) + 1), 2); // the weeks down to the picked day at once, as Day shrinks into it; the rest over the next frames
  const label = (d: Date, o: Intl.DateTimeFormatOptions) => fmtDate(d, o);

  let gridW = $state(0);
  let gridH = $state(0);
  let scrollY = $state(0);
  // Weeks share the height, but never below ROW.
  const rowH = $derived(Math.max(ROW, (gridH - (weeks - 1) * GAP) / weeks));
  // Chips that fit under the date in one cell (the date and padding take 32 px).
  const fit = $derived(Math.floor((rowH - 32) / CHIP));

  const bands = $derived(runs(beside.events).filter((r) => r.band && !isStretch(r) && r.kind !== "birthday"));
  const inBand = $derived(new Set(bands.flatMap((r) => r.events.map((e) => e.id))));
  // Per week: its bars. A cell has room for `most` lines of them (one line stays for chips); the rest is in "+N more".
  const allBars = $derived(Array.from({ length: weeks }, (_, w) => barsIn(bands, cells[w * 7], 7).map((b) => ({ ...b, w }))));
  const most = $derived(Math.max(1, fit - 1));
  const weekBars = $derived(allBars.map((bars) => bars.filter((b) => b.row < most)));
  const cut = $derived(cells.map((_, ci) => allBars[Math.floor(ci / 7)].filter((b) => b.row >= most && b.s <= ci % 7 && ci % 7 < b.e).length));
  // Per day: the bar lines over it, so a day under no bar keeps its room for chips.
  const lines = $derived(cells.map((_, ci) => weekBars[Math.floor(ci / 7)].reduce((m, b) => (b.s <= ci % 7 && ci % 7 < b.e ? Math.max(m, b.row + 1) : m), 0)));
  const plain = $derived(beside.events.filter((e) => !inBand.has(e.id)));
  // The colour of each day is that of its shortest period. A name stands once in each week, on the first day that has its colour and no other name.
  const tints = $derived(cells.map((d) => quietOn(beside.quiet, d)));
  const said = $derived.by(() => {
    const out: string[][] = cells.map(() => []);
    for (let w = 0; w < weeks; w++) {
      const days = [0, 1, 2, 3, 4, 5, 6].map((i) => w * 7 + i);
      for (const q of new Set(days.flatMap((i) => tints[i]))) {
        const its = days.filter((i) => tints[i].includes(q)), at = its.find((i) => tints[i][0] === q && !out[i].length) ?? its.find((i) => !out[i].length) ?? its[0];
        out[at].push(q.name);
      }
    }
    return out;
  });
  const items = $derived(perDay(plain, from, cells.length));

  // ---- The popover ----

  let popH = $state(0); // the tallest the open card was: when it gets lower, as for "Delete which days?", its top stays
  let draftKey = $state(0);
  let picked = $state(0); // the cell the popover opened from
  let by: Element | null = null; // and the event in it

  function open(ev: Ev, ci: number, el: Element) {
    if (cal.openPerson(ev, el) || ev.id.startsWith("tmp-")) return; // a tmp- one is still saving
    draftKey++;
    popH = 0;
    picked = ci;
    by = el;
    draft = toDraft(ev);
  }

  /** A new event today at the next free time, or at 9:00 on the 1st when today is in another month. */
  export const newNow = () => newAt(clock.getMonth() === day.getMonth() && clock.getFullYear() === day.getFullYear() ? midnight(clock) : new Date(day.getFullYear(), day.getMonth(), 1));
  /** A new event on this day: today at the next free time, on another day from 9:00. */
  function newAt(d: Date) {
    const to = cal.newCal();
    if (!to) return cal.cantNew();
    const [s, e] = nextFree(timedOn(cal.events, d), +d === +midnight(clock) ? minutesInDay(clock, d) : 9 * 60);
    draftKey++;
    popH = 0;
    picked = daysBetween(from, d);
    by = null;
    draft = newDraft(to.id, d, s, e);
  }

  async function save(d: Draft, gone = false) {
    if (!gone) draft = null;
    const old = !!d.id && cal.events.some((x) => x.id === d.id);
    const saved = await cal.save(d);
    const shown = daysBetween(from, d.date);
    if (saved && (shown < 0 || shown >= cells.length)) cal.say(`${old ? "Moved" : "Added"} to ${label(d.date, { weekday: "long", day: "numeric", month: "long" })}.`);
    return saved;
  }

  // ---- A chip dragged to another day: with a mouse, as in Week. Of a repeat only this day moves. By key the card changes the day. ----

  type Thing = { ev: Ev } | { due: Due };
  let drag = $state<{ it: Thing; key: string; name: string; from: string; x0: number; y0: number; x: number; y: number; on: boolean; to: string } | null>(null);
  function grab(e: PointerEvent, it: Thing, from: Date) {
    if (e.button !== 0 || e.pointerType === "touch" || ("ev" in it && !cal.writable(it.ev))) return;
    const [x, y] = [e.clientX, e.clientY];
    drag = { it, key: "ev" in it ? it.ev.id : it.due.key, name: "ev" in it ? mark(it.ev.title).name : it.due.name, from: ymd(from), x0: x, y0: y, x, y, on: false, to: "" };
    cal.hold = true;
  }
  function pointermove(e: PointerEvent) {
    if (!drag) return;
    [drag.x, drag.y] = [e.clientX, e.clientY];
    if (Math.hypot(drag.x - drag.x0, drag.y - drag.y0) > 5) { drag.on = true; draft = null; }
    const over = box?.contains(document.elementFromPoint(drag.x, drag.y)) && document.elementsFromPoint(drag.x, drag.y).find((x) => x.classList.contains("cell"));
    drag.to = drag.on && over ? (over as HTMLElement).dataset.day! : "";
  }
  function drop(cancel: boolean) {
    const d = drag;
    if (!d) return;
    drag = null;
    cal.hold = false;
    if (cal.stale) queueMicrotask(cal.load); // after the write this drop starts
    if (!d.on) return;
    const eat = (e: MouseEvent) => e.stopPropagation(); // the press was a drag: its click opens nothing
    addEventListener("click", eat, { capture: true, once: true });
    setTimeout(() => removeEventListener("click", eat, true));
    if (!cancel && d.to && d.to !== d.from) void move(d.it, parse(d.from), parse(d.to), d.name);
  }
  async function move(it: Thing, from: Date, to: Date, name: string) {
    const says = `Moved to ${label(to, { weekday: "short", day: "numeric", month: "short" })}:`;
    if ("due" in it) return void ((await beside.toDay(it.due, to)) && offerBack(says, name, () => beside.toDay(it.due, from)));
    const { ev } = it, d = toDraft(ev), { start, end } = fromDraft({ ...d, date: addDays(d.date, daysBetween(from, to)) });
    let id = ev.id;
    if (await cal.update(id, { ...ev, start, end }, undefined, false, (e) => (id = e.id))) offerBack(says, name, async () => {
      const now = cal.every.find((e) => e.id === id);
      if (!now) throw `Open ${label(to, { month: "long" })} first, then move “${name}” back.`;
      await cal.update(id, { ...now, start: ev.start, end: ev.end });
    });
  }

  const anchor = $derived.by(() => {
    const [col, row] = [picked % 7, Math.floor(picked / 7)];
    const w = gridW / 7;
    const left = col < 4 ? (col + 1) * w + 8 : col * w - POP - 8;
    // In the scrolled grid: at its week, kept inside what shows.
    return { left, top: Math.max(scrollY, Math.min(row * (rowH + GAP), scrollY + gridH - popH)) };
  });

  const newOn = $derived(draft && !draft.id ? daysBetween(from, draft.date) : -1);
  const todayAt = $derived(daysBetween(from, clock)); // the cell of today; outside the grid in another month

  // A window too low for every week: the week of today shows whole, another month starts at its top.
  let box = $state<HTMLElement>();
  $effect(() => {
    if (!box || !gridH) return;
    const at = day.getMonth() === new Date().getMonth() ? daysBetween(from, new Date()) : -1;
    const row = at >= 0 && at < cells.length ? Math.floor(at / 7) : 0;
    box.scrollTop = Math.max(0, (row + 1) * (rowH + GAP) - GAP - gridH);
  });
</script>

<svelte:window
  onkeydown={(e) => e.key === "Escape" && (drag ? drop(true) : draft && (draft = null))}
  onpointermove={pointermove}
  onpointerup={() => drop(false)}
  onpointercancel={() => drop(true)}
  onpointerdown={(e) => draft && !(e.target as HTMLElement).closest(".popwrap, .cell, .cal-new, .selmenu") && (draft = null)}
/>

<div class="mg card">
  <div class="dows" aria-hidden="true">
    {#each cells.slice(0, 7) as d (d.getTime())}<span>{label(d, { weekday: "short" })}</span>{/each}
  </div>
  <div class="win" data-strip>
  <div bind:this={box} data-pane class="weeks nobar" style:--gap="{GAP}px" style:--weeks={weeks} style:--row="{ROW}px" bind:clientWidth={gridW} bind:clientHeight={gridH} onscroll={(e) => (scrollY = e.currentTarget.scrollTop)}>
    {#each cells.slice(0, stage.n * 7) as d, ci (d.getTime())}
      {@const room = Math.max(1, fit - lines[ci])}
      {@const todo = beside.dueOn(d)}
      {@const gym = beside.gymOn(d)}
      {@const list = [...items[ci], ...gym.map((g) => ({ plan: g, id: `gym:${g.name}` })), ...todo.map((due) => ({ due, id: due.key }))]}
      {@const shown = list.length + (cut[ci] ? 1 : 0) > room ? list.slice(0, room - 1) : list}
      {@const more = list.length - shown.length + cut[ci]}
      {@const q = tints[ci][0]}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div
        class="cell"
        class:q
        class:stretch={q}
        class:a={q && +q.from === +d}
        class:b={q && +q.to === +addDays(d, 1)}
        data-day={ymd(d)}
        style:--tone={q?.tone}
        style:grid-column={(ci % 7) + 1}
        style:grid-row={Math.floor(ci / 7) + 1}
        class:out={d.getMonth() !== day.getMonth()}
        class:today={ci === todayAt}
        class:into={drag?.to === ymd(d) && drag.to !== drag.from}
        onclick={() => (draft ? (draft = null) : onday(d))}
      >
        <button class="num" aria-label="Open {label(d, { weekday: 'long', day: 'numeric', month: 'long' })}" onclick={(e) => (e.stopPropagation(), (draft = null), onday(d))}>
          {d.getDate()}
        </button>
        <button class="plus" aria-label="New event on {label(d, { weekday: 'long', day: 'numeric', month: 'long' })}" onclick={(e) => (e.stopPropagation(), newAt(d))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3.5v9M3.5 8h9" /></svg></button>
        {#if said[ci].length}<span class="qname serif-i">{said[ci].join(" · ")}</span>{/if}
        {#if lines[ci]}<span class="lane-gap" style:height="{lines[ci] * CHIP}px"></span>{/if}
        {#each shown as ev (ev.id)}
          {#if "due" in ev}
            <TaskChip due={ev.due} {beside} pulling={drag?.on && drag.key === ev.due.key} onopen={(el) => ontodo(ev.due, d, el)} onpull={(e) => grab(e, { due: ev.due }, d)} />
          {:else if "plan" in ev}
            <a class="chip gym" class:done={ev.plan.done} href="/fitness" onclick={(e) => e.stopPropagation()}><Mark is={ev.plan.done ? "done" : "gym"} /><i class="t">{ev.plan.name}</i></a>
          {:else}
          <button
            class="chip planned"
            class:timed={!ev.all_day}
            class:open={draft?.id === ev.id}
            class:pulling={drag?.on && drag.key === ev.id}
            class:past={!ev.all_day && new Date(ev.end) < clock}
            style:--cal={cal.tint(ev)}
            onpointerdown={(e) => grab(e, { ev }, d)}
            onclick={(e) => (e.stopPropagation(), open(ev, ci, e.currentTarget))}
          >
            {#if mark(ev.title).kind === "birthday"}<Mark is="cake" />{/if}<span class="t">{mark(ev.title).name}</span>
          </button>
          {/if}
        {/each}
        {#if ci === newOn}
          <span class="chip new-ev"><span class="t">{draft?.title.trim() || "New event"}</span></span>
        {/if}
        {#if more}
          <button class="more" onclick={(e) => (e.stopPropagation(), onday(d))}>{more} more</button>
        {/if}
      </div>
    {/each}

    {#each weekBars.slice(0, stage.n).flat() as b (b.run.key + b.w)}
      <button
        class="daybar band planned"
        class:head={b.head}
        class:tail={b.tail}
        class:open={b.run.events.some((e) => e.id === draft?.id)}
        style:--cal={b.run.tone}
        style:grid-column="{b.s + 1} / {b.e + 1}"
        style:grid-row={b.w + 1}
        style:margin-top="{TOP + b.row * CHIP}px"
        onclick={(e) => open(instanceOn(b.run, cells[b.w * 7 + b.s]), b.w * 7 + b.s, e.currentTarget)}
      >
        <b>{b.run.name}</b>{#if b.head && b.run.band}<span class="when">{spanLabel(b.run.from, b.run.to)}</span>{/if}
      </button>
    {/each}

    <!-- One keyed list, not #if and #key inside each other: only so does the card move in and out. -->
    {#each draft && cal.phase === "ready" ? [draftKey] : [] as k (k)}
      <div class="pop-at" style:left="{anchor.left - 12}px" style:width="{POP + 24}px">
        <EventPopover
          bind:draft={() => draft!, (d) => (draft = d)}
          bind:height={() => popH, (h) => (popH = Math.max(popH, h))}
          calendars={cal.calendars}
          readOnly={!!draft?.id && !cal.calendars.find((c) => c.id === draft!.calendar_id)?.writable}
          top={anchor.top}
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
      </div>
    {/each}
  </div>
  </div>
</div>

{#if drag?.on}<span class="carry float" style:transform="translate({drag.x + 10}px, {drag.y - 14}px)" aria-hidden="true" use:portal>{drag.name}</span>{/if}

<style>
  .mg { display: flex; flex-direction: column; height: 100%; min-height: 0; overflow: clip; }
  .win { position: relative; flex: 1; min-height: 0; display: flex; }
  .dows { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); padding: 10px 0 6px; }
  .dows span { padding-left: 12px; font-size: 12px; font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--ink-faint); }

  .weeks {
    position: relative;
    flex: 1; min-height: 0;
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    grid-template-rows: repeat(var(--weeks), minmax(var(--row), 1fr));
    gap: var(--gap);
    overflow-y: auto;
  }
  .cell {
    min-width: 0; min-height: 0; overflow: hidden;
    display: flex; flex-direction: column; gap: 1px;
    position: relative;
    padding: 4px 6px 2px;
    border-top: 1px solid var(--card-line);
    cursor: pointer;
    transition: background-color 150ms var(--ease-out);
  }
  .cell.a { border-top-left-radius: 14px; }
  .cell.b { border-bottom-right-radius: 14px; }
  .cell.out > :global(:not(.qname, .plus)) { opacity: 0.6; }
  @media (hover: hover) and (pointer: fine) {
    .cell:hover { background: color-mix(in oklab, var(--accent) 6%, transparent); }
    .cell.q:hover { background: color-mix(in oklab, var(--tone) calc(var(--stretch) + 6%), transparent); }
  }
  .qname {
    position: absolute; left: 38px; right: 23px; top: 5px;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap; pointer-events: none;
    font-size: 17px; line-height: 22px; color: color-mix(in oklab, var(--tone) 55%, var(--ink));
  }

  button { border-radius: 8px; transition: transform 160ms var(--ease-out), background-color 150ms var(--ease-out); }
  button:active { transform: scale(0.97); }
  .num {
    align-self: flex-start;
    min-width: 24px; height: 24px; padding: 0 4px; border-radius: 999px;
    font-size: 13px; font-weight: 700; font-variant-numeric: tabular-nums;
  }
  @media (hover: hover) and (pointer: fine) {
    .num:hover { background: var(--hover); }
  }
  /* Its room is kept from the start. It shows under the mouse and with the keyboard; with a finger the day is pressed. */
  .plus { position: absolute; top: 5px; right: 2px; display: none; place-items: center; width: 21px; height: 21px; border-radius: 50%; color: var(--ink-soft); opacity: 0; transition: opacity 120ms var(--ease-out), background-color 150ms var(--ease-out), transform 160ms var(--ease-out); }
  .plus svg { width: 13px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .plus:focus-visible { opacity: 1; }
  @media (hover: hover) and (pointer: fine) { .plus { display: grid; } .cell:hover .plus { opacity: 1; } .plus:hover { background: var(--hover); color: var(--ink); } }
  .cell.into { background: color-mix(in oklab, var(--accent) 16%, transparent); }
  .chip.pulling { opacity: 0.4; }
  .carry { position: fixed; left: 0; top: 0; z-index: 95; max-width: 220px; padding: 6px 14px; border-radius: 999px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; font-weight: 600; pointer-events: none; }
  .cell.today .num { background: var(--accent); color: var(--accent-ink); }

  .lane-gap { flex: none; }
  .chip {
    flex: none;
    border-radius: 999px;
    height: 17px; padding: 0 6px;
    display: flex; align-items: center; gap: 3px;
    text-align: left; font-size: 11.5px; font-weight: 500; line-height: 17px; letter-spacing: -0.005em;
    white-space: nowrap; overflow: hidden;
  }
  .chip.timed::before { content: ""; flex: none; width: 7px; height: 7px; border-radius: 50%; background: var(--cal); }
  .chip.past { opacity: 0.7; }
  .cell :global(.task) { --box: 20px; --ring: 11px; flex: none; height: 17px; margin: 0; border-radius: 999px; font-size: 11.5px; }
  .chip.gym { background: none; border: 1.5px dashed color-mix(in oklab, var(--ring-3) 60%, var(--glass-solid)); color: var(--ink); text-decoration: none; line-height: 14px; }
  .chip.done { opacity: 0.65; }
  .chip.open { box-shadow: inset 0 0 0 1.5px var(--cal); }
  .t { min-width: 0; padding-bottom: 2px; margin-bottom: -2px; overflow: hidden; text-overflow: ellipsis; }
  .new-ev { --cal: var(--accent); border: 1.5px dashed var(--accent); background: transparent; color: var(--ink-soft); }
  /* A run of days: one bar over the cells and the gaps between them (look: bar.css). */
  .band { align-self: start; z-index: 1; height: 17px; font-size: 11.5px; line-height: 17px; }
  .band.head { margin-left: 5px; }
  .band.tail { margin-right: 5px; }
  .more { align-self: flex-start; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; border-radius: 999px; padding: 0 6px; height: 17px; font-size: 11.5px; font-weight: 600; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) {
    .more:hover { background: var(--hover); color: var(--ink); }
  }

  .pop-at { position: absolute; top: 0; height: 0; z-index: 6; }
</style>
