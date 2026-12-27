<!-- The day's schedule from the calendar: read, add, move, resize and delete. Today only places it. -->
<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { Spring } from "svelte/motion";
  import { fade } from "svelte/transition";
  import { untrack } from "svelte";
  import { STEP, snap, midnight, minutesInDay, atMinutes, weekRange, shift, hhmm, toHHMM, nextFree, timedOn, timesOn, runs, mark, instanceOn, longThings, dragged, labelled, drawnLanes, DAY_MIN, MIN_EV, MIN_EV_TOUCH, beside, parseTime, ymd } from "./calendar-time";
  import EventPopover, { type Draft } from "./calendar/EventPopover.svelte";
  import { holdFirst, keepStill } from "./calendar/finger";
  import { phone } from "$lib/phone";
  import { nowNext } from "$lib/overview/brief";
  import BirthdayCard from "./calendar/BirthdayCard.svelte";
  import { CalendarStore, newDraft, toDraft, type Ev } from "./calendar/store.svelte";
  import Legend from "./calendar/Legend.svelte";
  import DayCards from "./calendar/DayCards.svelte";
  import "./calendar/bar.css";

  let { day = new Date() }: { day?: Date } = $props();

  let boxH = $state(0);

  const cal = new CalendarStore(() => weekRange(day));
  let clock = $state(new Date());
  let scroller = $state<HTMLElement>();
  let scrolled = false;

  const weekKey = $derived(weekRange(day)[0].getTime());
  $effect(() => {
    weekKey;
    untrack(cal.load);
  });

  $effect(() => {
    const tick = setInterval(() => (clock = new Date()), 30_000);
    const stop = cal.live();
    return () => {
      clearInterval(tick);
      stop();
    };
  });

  // ---- The day ----

  const isToday = $derived(midnight(day).getTime() === midnight(clock).getTime());
  const { writable } = cal;

  const timed = $derived(timedOn(cal.events, day));
  const allRuns = $derived(runs(cal.events));
  // shortcut: a repeat's first and last day are as far as the loaded weeks reach; fine for the Today page.
  const allDay = $derived(longThings(allRuns, day, 0));
  const toneOf = $derived(new Map(allRuns.filter((r) => r.band).flatMap((r) => r.events.map((e) => [e.id, r.tone] as const))));
  const evColor = (ev: Ev) => toneOf.get(ev.id) ?? cal.tint(ev);

  const nowMin = $derived(minutesInDay(clock, day));
  // The whole day fits the box.
  const PX = $derived(Math.max(1, boxH - 17) / DAY_MIN);
  const top = (min: number) => min * PX;
  const least = $derived(phone.current ? MIN_EV_TOUCH : MIN_EV);
  const laid = $derived(drawnLanes(timed, PX, least));

  // Only a box that scrolls opens on the hour before now; one that shows the whole day has nowhere to go.
  $effect(() => {
    if (cal.phase !== "ready" || !scroller || !boxH || scrolled) return;
    scrolled = true;
    if (isToday) scroller.scrollTop = Math.max(0, top(nowMin - 60));
  });

  const iso = (min: number) => atMinutes(day, min).toISOString();

  // ---- Drag to move, bottom edge to resize ----

  type Laid = (typeof laid)[number];
  let drag = $state<{ id: string; resize: boolean; y0: number; delta: number; moved: boolean; finger: boolean } | null>(null);
  let tap: (() => void) | null = null; // what a finger's tap does, run on the click so nothing new comes under it
  $effect(() => keepStill(() => !!drag));
  let held = $state<{ id: string; resize: boolean } | null>(null);
  const offset = new Spring(0, { stiffness: 0.25, damping: 0.75 });

  function grab(e: PointerEvent, ev: Laid, resize: boolean) {
    if (e.button !== 0) return;
    e.stopPropagation();
    const mine = writable(ev) && ev.whole;
    const y = e.clientY;
    tap = null;
    if (e.pointerType === "touch") {
      tap = () => open(ev); // on the grip too: it can cover a short block
      if (mine) holdFirst(e, () => ((tap = null), lift(ev, resize, y, true)));
      return;
    }
    if (!mine) return open(ev);
    e.preventDefault();
    lift(ev, resize, y, false);
  }

  function lift(ev: Laid, resize: boolean, y: number, finger: boolean) {
    drag = { id: ev.id, resize, y0: y, delta: 0, moved: false, finger };
    cal.hold = true;
    held = { id: ev.id, resize };
    offset.set(0, { instant: true });
  }

  function pointermove(e: PointerEvent) {
    if (!drag) return;
    const dy = e.clientY - drag.y0;
    if (Math.abs(dy) > 3) drag.moved = true;
    const ev = laid.find((x) => x.id === drag!.id);
    if (!drag.moved || !ev) return;
    const [s, en] = shift(ev.s, ev.e, dragged(dy, PX), drag.resize);
    drag.delta = drag.resize ? en - ev.e : s - ev.s;
    offset.set(drag.resize ? top(en) - top(ev.e) : top(s) - top(ev.s));
  }

  function pointerup() {
    if (!drag) return;
    const d = drag;
    drag = null;
    cal.hold = false;
    if (cal.stale) queueMicrotask(cal.load); // after any write this drop starts, which then loads when done
    const ev = laid.find((x) => x.id === d.id);
    if (!ev) return;
    if (!d.moved) return open(ev); // a press, on the lower edge too: that is half of a short block
    if (!d.delta) return void offset.set(0);
    move(ev, d.delta, d.resize);
  }

  // The page took the finger: the block goes back.
  function cancel() {
    drag = null;
    cal.hold = false;
    if (cal.stale) queueMicrotask(cal.load);
    offset.set(0);
  }

  function move(ev: Laid, delta: number, resize: boolean) {
    const [s, e] = shift(ev.s, ev.e, delta, resize);
    if (s === ev.s && e === ev.e) return;
    // The block's base jumps by delta; start the offset from where the eye sees it and settle to 0.
    held = { id: ev.id, resize };
    offset.set(offset.current - (resize ? top(e) - top(ev.e) : top(s) - top(ev.s)), { instant: true });
    offset.set(0);
    // ev.e is padded to one step for drawing; a move keeps the real length. A resize sets the end the user sees.
    const before = cal.events.find((x) => x.id === ev.id)!;
    cal.update(ev.id, resize ? { ...before, end: iso(e) } : { ...before, start: iso(s), end: iso(minutesInDay(new Date(ev.end), day) + s - ev.s) });
  }

  function keys(e: KeyboardEvent, ev: Laid) {
    const step = e.key === "ArrowUp" ? -STEP : e.key === "ArrowDown" ? STEP : 0;
    if (step && writable(ev) && ev.whole) {
      e.preventDefault();
      move(ev, step, e.shiftKey);
    } else if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      open(ev);
    } else if ((e.key === "Delete" || e.key === "Backspace") && writable(ev)) {
      e.preventDefault();
      open(ev);
    }
  }

  // ---- The popover: create and edit ----

  let draft = $state<Draft | null>(null);
  let popH = $state(0);
  let cardH = $state(0);
  let scrollY = $state(0);
  let card = $state<HTMLElement>();

  let picked: [number, number] = [0, 0]; // where a new event's popover opened; it stays there while quick add moves the times
  let draftKey = $state(0); // a new popover for each open, not for each change inside it

  function open(ev: Ev, el: Element = card!) {
    if (cal.openPerson(ev, el)) return void (draft = null);
    if (ev.id.startsWith("tmp-")) return; // still saving
    draftKey++;
    draft = toDraft(ev);
  }

  function fresh(s: number, e: number) {
    const to = cal.newCal();
    if (!to) return cal.cantNew();
    draftKey++;
    picked = [s, e];
    draft = newDraft(to.id, day, s, e);
  }

  function newNow() {
    const [s, e] = nextFree(timed, isToday ? nowMin : 9 * 60);
    fresh(s, e);
    scroller?.scrollTo({ top: Math.max(0, top(s) - 80), behavior: "smooth" });
  }

  async function save(d: Draft) {
    draft = null;
    const old = d.id && cal.events.find((x) => x.id === d.id);
    const saved = await cal.save(d);
    // Its day is not the one on screen: say where it went. An old event that began on another day and stays there needs no word.
    if (saved && midnight(d.date).getTime() !== midnight(day).getTime() && (!old || ymd(d.date) !== ymd(parseTime(old.start, old.all_day)))) cal.say(`${old ? "Moved" : "Added"} to ${label(d.date)}.`);
    return saved;
  }

  // ---- Click or drag on empty time to pick a range ----

  let sel = $state<{ a: number; b: number; at: number; y0: number } | null>(null);
  let slotsEl = $state<HTMLElement>();
  let fingerDown = false;
  const minuteAt = (y: number) => Math.max(0, Math.min(1440, (y - slotsEl!.getBoundingClientRect().top) / PX));

  function slotDown(e: PointerEvent) {
    if (e.button !== 0) return;
    fingerDown = false;
    if (draft) return void (draft = null); // a click outside the popover closes it
    if (e.pointerType === "touch") return void (fingerDown = true); // the click decides: a swipe scrolls
    const m = minuteAt(e.clientY);
    sel = { a: snap(m), b: snap(m), at: m, y0: e.clientY };
  }

  // A finger's tap on empty time: an hour from the half hour under it.
  function slotTap(e: MouseEvent) {
    if (!fingerDown || e.target !== e.currentTarget) return;
    fingerDown = false;
    const box = slotsEl!.getBoundingClientRect(), gutter = parseFloat(getComputedStyle(slotsEl!).getPropertyValue("--gutter"));
    const near = beside(laid, (e.clientX - box.left - gutter) / (box.width - gutter), e.clientY - box.top, PX, least);
    if (near) return open(near);
    const s = Math.min(Math.floor(minuteAt(e.clientY) / 30) * 30, 1440 - 60);
    fresh(s, s + 60);
  }

  function slotMove(e: PointerEvent) {
    if (sel && Math.abs(e.clientY - sel.y0) > 4) sel.b = snap(minuteAt(e.clientY));
  }

  function slotUp() {
    if (!sel) return;
    const { a, b, at } = sel;
    sel = null;
    if (a === b) {
      // A click: an hour from the half hour under the pointer.
      const s = Math.min(Math.floor(at / 30) * 30, 1440 - 60);
      return fresh(s, s + 60);
    }
    const s = Math.max(0, Math.min(a, b));
    fresh(s, Math.min(1440, Math.max(s + STEP, a < b ? b : a + STEP)));
  }

  const ghost = $derived.by(() => {
    if (sel) return sel.a === sel.b ? null : { s: Math.min(sel.a, sel.b), e: Math.max(sel.a, sel.b, Math.min(sel.a, sel.b) + STEP) };
    if (draft && !draft.id && !draft.allDay && draft.e > draft.s && midnight(draft.date).getTime() === midnight(day).getTime()) return { s: draft.s, e: draft.e };
    return null;
  });

  // Where the popover sits, in card pixels: under the event or selection, or above it when there is no room.
  const anchor = $derived.by(() => {
    if (!draft || !scroller) return { top: 0, above: false };
    const base = scroller.offsetTop + 8 - scrollY;
    const ev = draft.id ? laid.find((x) => x.id === draft!.id) : null;
    const span = draft.id ? (ev ? [ev.s, ev.e] : null) : picked;
    // All-day events anchor to the top of the grid.
    const [a, b] = span ? [base + top(span[0]), base + top(Math.min(span[1], 1440))] : [scroller.offsetTop - 8, scroller.offsetTop - 8];
    const below = b + 8;
    // Room below ends at the card's foot or the window's, whichever comes first.
    const room = Math.min(cardH, innerHeight - (card?.getBoundingClientRect().top ?? 0));
    if (below + popH <= room - 8 || a - 8 - popH < 8) return { top: Math.max(8, Math.min(below, cardH - popH - 8)), above: false };
    return { top: a - 8 - popH, above: true };
  });

  // What runs now, or what comes next today: the same words as on the Overview.
  const pick = $derived(isToday ? nowNext(timed.filter((ev) => !ev.id.startsWith("tmp-")), +clock) : null);

  const label = (d: Date) => fmtDate(d, { weekday: "long", day: "numeric", month: "long" });
</script>

<svelte:window
  onpointermove={(e) => (pointermove(e), slotMove(e))}
  onpointerup={() => (pointerup(), slotUp())}
  onpointercancel={() => (drag && cancel(), (sel = null))}
  onkeydown={(e) => e.key === "Escape" && draft && (draft = null)}
  onpointerdown={(e) => draft && !(e.target as HTMLElement).closest(".popwrap, .ev, .daycard, .slots, .new, .selmenu") && (draft = null)}
/>

<section class="card schedule" data-tell="Your calendar for the day; New adds an event." bind:this={card} bind:clientHeight={cardH}>
  <header>
    <div class="title">
      <h2>Schedule</h2>
      <span class="date">{isToday ? "Today" : label(day)}</span>
    </div>
    {#if cal.phase === "ready"}
      <div class="tools">
        {#if cal.offline}
          <button class="chip" onclick={cal.load} transition:fade={{ duration: 160 }}>Offline · Retry</button>
        {/if}
        <Legend {cal} />
        <button class="new" onclick={newNow}>
          <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M6 2v8M2 6h8" /></svg>
          New
        </button>
      </div>
    {/if}
  </header>
  {#if pick && cal.phase === "ready"}
    <p class="next" transition:fade={{ duration: 160 }}><strong>{pick.on ? "Now" : "Next up"}</strong> · {mark(pick.ev.title).name} {pick.on ? `until ${hhmm(new Date(pick.ev.end))}` : `at ${hhmm(new Date(pick.ev.start))}`}</p>
  {/if}

  {#if cal.phase === "not set up" || cal.phase === "not signed in"}
    <div class="nocal"><p>Your events are not in Life OS yet.</p><a class="btn sm" href="/calendar/details">Set it up</a></div>
  {:else}
    {#if allDay.length}
      <div class="allday">
        {#key midnight(day).getTime()}
          <DayCards {cal} runs={allDay} day={midnight(day)} today={clock} open={draft?.id} onopen={(r, el) => open(instanceOn(r, midnight(day)), el)} />
        {/key}
      </div>
    {/if}

    <div class="scroll nobar" bind:this={scroller} bind:clientHeight={boxH} onscroll={(e) => (scrollY = e.currentTarget.scrollTop)}>
      <div class="grid" style:height="{DAY_MIN * PX}px">
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class="slots" bind:this={slotsEl} onpointerdown={slotDown} onclick={slotTap}>
          {#each Array(24) as _, h}
            <div class="row" style:top="{top(h * 60)}px">
              {#if h % labelled(PX) === 0}<span class="hour" class:under={isToday && Math.abs(top(h * 60) - top(nowMin)) < 18}>{toHHMM(h * 60)}</span>{/if}
            </div>
          {/each}
        </div>

        {#if cal.phase === "loading"}
          <div class="ghost-ev" style:top="{top(9 * 60)}px" style:height="{top(10.5 * 60) - top(9 * 60)}px"></div>
          <div class="ghost-ev" style:top="{top(11 * 60)}px" style:height="{top(12 * 60) - top(11 * 60)}px"></div>
        {:else if !laid.length && !draft && !sel}
          <p class="empty" style:top="{top(isToday ? Math.min(nowMin, 22 * 60) : 9 * 60) + 10}px" in:fade={{ duration: 200 }}>
            {cal.offline ? "Offline. Life OS will look again soon." : "Nothing planned. Click a time to add something."}
          </p>
        {/if}

        {#each laid as ev (ev.id)}
          {@const lift = held?.id === ev.id ? offset.current : 0}
          {@const h = Math.max(least, top(ev.e) - top(ev.s) - 2 + (held?.resize ? lift : 0))}
          {@const short = h < 42 /* a name, its time and air need 42 px */}
          {@const says = timesOn(ev, day)}
          <div
            class="ev planned"
            class:short
            style:--in={short ? `${Math.max(1, (h - 18) / 2)}px` : undefined}
            class:low={h < 58}
            class:past={+new Date(ev.end) < +clock}
            class:dragging={drag?.id === ev.id && drag.moved}
            class:lifted={drag?.finger && drag.id === ev.id}
            class:fixed={!writable(ev)}
            class:open={draft?.id === ev.id}
            style:--cal={evColor(ev)}
            style:top="{top(ev.s)}px"
            style:height="{h}px"
            style:left="calc(var(--gutter) + (100% - var(--gutter)) * {ev.col / ev.cols})"
            style:width="calc((100% - var(--gutter)) / {ev.cols} - 4px)"
            style:transform={held && !held.resize && held.id === ev.id ? `translateY(${lift}px)` : undefined}
            role="button"
            tabindex="0"
            aria-label="{mark(ev.title).name}, {says.spoken}"
            onpointerdown={(e) => grab(e, ev, false)}
            onclick={() => (tap?.(), (tap = null))}
            onkeydown={(e) => keys(e, ev)}
            in:fade={{ duration: 200 }}
          >
            <span class="ev-title">{mark(ev.title).name}</span>
            <!-- A short block beside another has room for its title only. -->
            {#if !short || ev.cols === 1 || (drag?.id === ev.id && drag.moved)}
              <span class="ev-time">
                {#if drag?.id === ev.id && drag.moved}
                  {@const [s, en] = shift(ev.s, ev.e, drag.delta, drag.resize)}
                  {toHHMM(s)} – {toHHMM(en)}
                {:else}
                  {says.full}
                {/if}
              </span>
            {/if}
            {#if writable(ev) && ev.whole}
              <span class="grip" aria-hidden="true" onpointerdown={(e) => grab(e, ev, true)}></span>
            {/if}
          </div>
        {/each}

        {#if ghost}
          <div class="ev draft" class:short={top(ghost.e) - top(ghost.s) < 44} style:--in="{Math.max(1, (top(ghost.e) - top(ghost.s) - 20) / 2)}px" style:top="{top(ghost.s)}px" style:height="{Math.max(least, top(ghost.e) - top(ghost.s) - 2)}px" style:left="var(--gutter)" style:width="calc(100% - var(--gutter) - 4px)">
            <span class="ev-title">{draft?.title.trim() || "New event"}</span>
            <span class="ev-time">{toHHMM(ghost.s)} – {toHHMM(ghost.e)}</span>
          </div>
        {/if}

        {#if isToday}
          <div class="now" style:transform="translateY({top(nowMin)}px)" aria-hidden="true">
            <span>{hhmm(clock)}</span>
          </div>
        {/if}

      </div>
    </div>
  {/if}

  <!-- One keyed list, not #if and #key inside each other: only so does the card move in and out. -->
  {#each draft && cal.phase === "ready" ? [draftKey] : [] as k (k)}
    <EventPopover
      bind:draft={() => draft!, (d) => (draft = d)}
      bind:height={popH}
      calendars={cal.calendars}
      readOnly={!!draft?.id && !cal.calendars.find((c) => c.id === draft!.calendar_id)?.writable}
      top={anchor.top}
      above={anchor.above}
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

  {#if cal.note}
    <p class="note" role="status" transition:fade={{ duration: 200 }}>{cal.note}</p>
  {/if}
</section>
{#each cal.birthday ? [cal.birthday] : [] as b (b)}<BirthdayCard {cal} {...b} />{/each}

<style>
  .schedule {
    --gutter: 56px;
    display: flex;
    flex-direction: column;
    padding: 20px 22px 16px;
    position: relative;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap; /* many calendars: the tools drop below the title */
    gap: 6px 12px;
    margin-bottom: 14px;
  }
  .title { display: flex; align-items: baseline; gap: 10px; min-width: 0; }
  h2 { margin: 0; font-size: 17px; font-weight: 600; }
  .date { font-family: var(--serif); font-size-adjust: none; font-style: italic; font-size: 17px; color: var(--ink-soft); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .tools { display: flex; align-items: center; justify-content: flex-end; flex-wrap: wrap; gap: 6px 8px; flex: 1 1 auto; min-width: 0; margin-left: auto; }
  .tools > :global(.legend) { flex: 0 1 auto; min-width: 0; }

  button { border-radius: 10px; min-height: 28px; }
  button:active:not(:disabled) { transform: scale(0.97); }
  button { transition: transform 160ms var(--ease), opacity 160ms var(--ease); }
  button:disabled { opacity: 0.55; cursor: default; }

  .new {
    display: inline-flex; align-items: center; gap: 6px;
    padding: 0 12px; border-radius: 999px;
    background: var(--accent);
    color: var(--accent-ink);
    font-size: 12px; font-weight: 600;
  }
  .new svg { width: 10px; height: 10px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .chip {
    padding: 0 10px;
    font-size: 12px; font-weight: 600;
    color: var(--gold);
    background: var(--bg-deep);
  }

  .next { margin: -8px 0 12px; font-size: 12px; color: var(--ink-soft); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .next strong { color: var(--accent); font-weight: 600; }

  .allday { display: flex; flex-wrap: wrap; gap: 6px; margin: -4px 0 10px var(--gutter); }
  /* One line each here: every pixel saved makes the hours taller. */
  .allday > :global(.card) { flex: 1 1 160px; flex-direction: row; flex-wrap: wrap; align-items: center; justify-content: space-between; column-gap: 8px; padding: 5px 12px; }
  .allday :global(.meter) { flex-basis: 100%; }

  .scroll {
    flex: 1 1 0;
    min-height: 270px;
    overflow-y: auto;
    margin: 0 -10px 0 0;
    padding-right: 10px;
  }
  .grid { position: relative; margin: 8px 0; }
  @media (max-width: 720px) {
    /* The hours keep a height a finger can use and the page scrolls: no scroller inside the card. */
    .schedule { padding: 14px 12px 10px; }
    .tools > :global(.legend) { display: none; }
    .new { min-height: 44px; padding-inline: 14px; }
    .scroll { flex: none; height: 760px; }
  }

  .slots { position: absolute; inset: 0; cursor: cell; }
  /* The lines start after the gutter, so the hour labels need no ground of their own. */
  .row {
    position: absolute; left: var(--gutter); right: 0;
    border-top: 1px solid var(--card-line);
  }
  .hour {
    position: absolute; left: calc(0px - var(--gutter)); top: -8px;
    width: calc(var(--gutter) - 12px);
    padding-right: 6px;
    font-size: 12px; color: var(--ink-faint);
    font-variant-numeric: tabular-nums;
  }
  .hour.under { visibility: hidden; } /* the "now" time sits on it */

  .ev {
    position: absolute;
    display: flex; flex-direction: column; gap: 1px;
    padding: 5px 11px;
    overflow: hidden;
    border-radius: 10px;
    cursor: grab;
    touch-action: manipulation; /* a swipe over it scrolls; a hold picks it up, see calendar/finger.ts */
    user-select: none;
    z-index: 1;
  }
  .ev::after {
    content: ""; position: absolute; inset: 0;
    background: var(--cal); opacity: 0; pointer-events: none;
    transition: opacity 160ms var(--ease);
  }
  .ev:hover::after { opacity: 0.1; }
  .ev.open { outline: 1.5px solid var(--cal); outline-offset: -1.5px; }
  .ev.fixed { cursor: pointer; }
  @media (pointer: coarse) { .ev.short .grip { display: none; } } /* a finger means to move a short block */
  .ev.past { opacity: 0.7; }
  .ev.lifted { z-index: 3; scale: 1.03; box-shadow: var(--shadow); }
  .ev.dragging { cursor: grabbing; z-index: 3; opacity: 1; box-shadow: var(--shadow); }
  /* What has no room on the one line wraps out of sight as a whole, as in the week. */
  .ev.short { z-index: 2; border-radius: 999px; flex-flow: row wrap; align-items: baseline; align-content: flex-start; gap: 40px 8px; padding-top: var(--in, 1px); padding-bottom: 1px; font-size: 12.5px; line-height: 16px; }
  /* Small like the calendar's blocks, so side-by-side events keep their titles; a tall block wraps to two lines. */
  .ev-title { flex: none; font-size: 12.5px; line-height: 16px; font-weight: 600; overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow-wrap: anywhere; }
  .ev.low .ev-title { -webkit-line-clamp: 1; line-clamp: 1; } /* no room for two lines and the time */
  .ev.short .ev-title { flex: none; max-width: 100%; display: block; white-space: nowrap; text-overflow: ellipsis; } /* a shrink under one pixel already cut it */
  .ev.short .ev-time { display: contents; }
  .ev-time { font-size: 11.5px; line-height: 15px; color: var(--ink-soft); font-variant-numeric: tabular-nums; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .grip {
    position: absolute; left: 0; right: 0; bottom: 0; height: 8px;
    cursor: ns-resize;
  }
  .ev.short .grip { height: 5px; }
  .grip::after {
    content: ""; position: absolute; left: 50%; bottom: 3px;
    width: 18px; height: 2px; margin-left: -9px; border-radius: 999px;
    background: var(--cal); opacity: 0;
    transition: opacity 160ms var(--ease);
  }
  .ev:hover .grip::after { opacity: 0.7; }

  .draft {
    --cal: var(--accent);
    background: transparent;
    border: 1.5px dashed var(--accent);
    box-shadow: none;
    cursor: default;
  }
  .draft { background: color-mix(in oklab, var(--accent) 7%, transparent); pointer-events: none; z-index: 3; }
  .draft .ev-title { color: var(--ink-soft); font-weight: 500; }

  .ghost-ev {
    position: absolute; left: var(--gutter); right: 30%;
    border-radius: 10px;
    background: var(--bg-deep);
    animation: breathe 1.4s var(--ease) 5 alternate;
  }
  @keyframes breathe { from { opacity: 0.5; } to { opacity: 1; } }

  .empty {
    position: absolute; left: var(--gutter); margin: 0;
    color: var(--ink-faint); background: var(--glass-solid); /* the hour lines stop behind the words */
    pointer-events: none;
  }

  .now {
    position: absolute; left: calc(var(--gutter) - 6px); right: 0; top: 0;
    height: 2px; margin-top: -1px;
    background: var(--ring-1);
    pointer-events: none;
    z-index: 1; /* under a block of one line: it would cross out its title */
    transition: transform 600ms var(--ease);
  }
  .now::before {
    content: ""; position: absolute; left: 0; top: -3px;
    width: 8px; height: 8px; border-radius: 50%;
    background: var(--ring-1);
  }
  .now span {
    /* In the gutter like the hour labels, as in TimeGrid: a wider label is cut off by the scroller. */
    position: absolute; left: calc(6px - var(--gutter)); top: -9px;
    width: calc(var(--gutter) - 8px); text-align: center;
    padding: 1px 0; border-radius: 999px;
    font-size: 12px; font-weight: 600; line-height: 16px;
    color: var(--accent-ink); background: var(--ring-1);
    font-variant-numeric: tabular-nums;
  }

  .note {
    margin: 10px 0 0; padding: 8px 12px;
    border-radius: 10px;
    background: var(--bg-deep);
    color: var(--ink-soft); font-size: 12px;
  }
</style>
