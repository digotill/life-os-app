<!-- Day and week views: one column per day. Drag on empty time to add, drag an event to move it across
     days and times, its bottom edge to resize. Arrow keys move a focused event, Shift resizes.
     A quiet period is a band behind its days. A to-do with a time and the gym plan stand in the hours too, each with its own look. -->
<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { Spring } from "svelte/motion";
  import { tick } from "svelte";
  import { thereAt } from "./there";
  import { STEP, snap, midnight, addDays, minutesInDay, atMinutes, shift, toHHMM, nextFree, timedOn, timesOn, daysBetween, runs, barsIn, mark, runWhen, instanceOn, dragged, labelled, drawnLanes, DAY_MIN, MIN_EV, MIN_EV_TOUCH, beside as nextTo, ymd } from "../calendar-time";
  import { goto } from "$app/navigation";
  import Mark from "./Mark.svelte";
  import TaskChip from "./TaskChip.svelte";
  import type { Beside, Due } from "./beside.svelte";
  import { fitted, linesOver, roomOver } from "./over";
  import { bandsIn, isStretch, quietOn, type Quiet } from "./quiet";
  import { TODO_LEN } from "./todo-time";
  import "./bar.css";
  import EventPopover, { type Draft } from "./EventPopover.svelte";
  import { holdFirst, keepStill } from "./finger";
  import { phone } from "$lib/phone";
  import { portal } from "$lib/media/portal";
  import { newDraft, toDraft, type CalendarStore, type Ev } from "./store.svelte";

  let {
    cal,
    beside,
    days,
    clock,
    draft = $bindable(null),
    onday,
    ontodo,
  }: {
    cal: CalendarStore; beside: Beside; days: Date[]; clock: Date; draft?: Draft | null; onday: (d: Date) => void;
    /** Opens the card of a to-do beside `el`. */
    ontodo: (t: Due, d: Date, el: Element) => void;
  } = $props();

  const GUTTER = 56;
  const POP = 340; // popover width
  const HOURS = Array.from({ length: 24 }, (_, h) => h);

  const n = $derived(days.length);
  // The whole day fits the box under the day names, however low the window is.
  let boxH = $state(0), allH = $state(0);
  const PX = $derived(Math.max(1, boxH - 4) / DAY_MIN);
  const py = (min: number) => min * PX;
  const least = $derived(phone.current ? MIN_EV_TOUCH : MIN_EV);
  const tall = (s: number, e: number) => Math.max(least, py(e) - py(s) - 2);
  /** A short block just before midnight is taller than its time: it ends with the day, not under the edge of the card. */
  const topOf = (s: number, h: number) => Math.min(py(s), py(DAY_MIN) - h);
  /** What stands in the hours: an event, a to-do that has a time, or the gym plan of the day. */
  type Block = Ev & { kind?: "todo" | "gym"; due?: Due; done?: boolean };
  const plans = $derived(days.map(beside.gymOn));
  const blocks = (d: Date, i: number): Block[] => {
    const at = (s: number, e: number) => ({ calendar_id: "", all_day: false, location: "", start: atMinutes(d, s).toISOString(), end: atMinutes(d, e).toISOString() });
    return [
      ...beside.events,
      ...beside.dueOn(d).flatMap((t): Block[] => (t.time ? [{ id: `todo:${t.key}`, title: t.name, kind: "todo", due: t, done: t.it.done, ...at(t.time.s, t.time.e) }] : [])),
      ...plans[i].flatMap((g): Block[] => (g.at !== null ? [{ id: `gym:${g.name}:${g.day}`, title: g.name, kind: "gym", done: g.done, ...at(g.at, Math.min(1440, g.at + 60)) }] : [])),
    ];
  };
  const cols = $derived(days.map((d, i) => drawnLanes(timedOn(blocks(d, i), d), PX, least)));
  const allRuns = $derived(runs(cal.events));
  const most = $derived(Math.floor((allH * 0.3) / 27));
  const allBars = $derived(barsIn(runs(beside.events).filter((r) => !isStretch(r)), days[0], n));
  const bands = $derived(bandsIn(beside.quiet, days[0], n));
  // Each day has one colour, as in the month: that of its shortest period.
  const tints = $derived(days.map((d) => quietOn(beside.quiet, d)[0]).flatMap((q, i, all) => (q && q !== all[i - 1] ? [{ q, s: i, e: ((e) => (e < 0 ? n : e))(all.findIndex((x, k) => k > i && x !== q)) }] : [])));
  // A timed repeat takes its band's colour in the grid too, so the days read as one thing.
  const toneOf = $derived(new Map(allRuns.filter((r) => r.band).flatMap((r) => r.events.map((e) => [e.id, r.tone] as const))));
  const colorOf = (ev: Block) => ev.kind === "todo" ? "var(--todo, var(--accent))" : ev.kind === "gym" ? "var(--ring-3)" : toneOf.get(ev.id) ?? cal.tint(ev);
  const fit = $derived(fitted(bands, allBars, n, most)), bars = $derived(fit.bars);
  const over = $derived(linesOver(bands, bars, n));
  type Top = { due: Due } | { gym: string; done: boolean };
  const tops = $derived(days.map((d, i): Top[] => [...plans[i].filter((g) => g.at === null).map((g) => ({ gym: g.name, done: g.done })), ...beside.dueOn(d).filter((t) => !t.time).map((due) => ({ due }))]));
  // The part over the hours takes about a third of a low window at most, so the hours keep their height. The rest is "N more", which opens the day.
  const rooms = $derived(roomOver(tops.map((t) => t.length), over.from, most));
  const todayIdx = $derived(days.findIndex((d) => daysBetween(d, clock) === 0));
  const nowMin = $derived(minutesInDay(clock, midnight(clock)));
  const label = (d: Date, o: Intl.DateTimeFormatOptions) => fmtDate(d, o);

  let gridEl = $state<HTMLElement>();
  let gridW = $state(0);
  const colW = $derived((gridW - GUTTER) / n);

  // ---- On a phone the hours are taller than the window: the page opens at its top, and scrolls to now only when now is under its foot ----

  let opened = false;
  $effect(() => {
    if (!gridEl || opened) return;
    opened = true;
    // A frame later: the layout has scrolled the new page to its top by then.
    requestAnimationFrame(() => {
      const m = main();
      if (todayIdx >= 0 && m && gridEl && gridEl.getBoundingClientRect().top + py(nowMin) > m.getBoundingClientRect().bottom - 32) scrollToNow();
    });
  });

  const main = () => gridEl?.closest<HTMLElement>(".main") ?? null;
  /** Scroll so minute `m` sits in the upper third of the window. A window that shows the whole day has nowhere to go. */
  function scrollTo(m: number, smooth: boolean) {
    const at = main();
    if (at && gridEl) at.scrollTo({ top: at.scrollTop + gridEl.getBoundingClientRect().top + py(m) - at.getBoundingClientRect().top - at.clientHeight / 3, behavior: smooth ? "smooth" : "auto" });
  }
  export const scrollToNow = () => scrollTo(nowMin, false);

  // ---- Drag to move across days and times, bottom edge to resize ----

  type Laid = (typeof cols)[number][number];
  let drag = $state<{ id: string; i: number; resize: boolean; x0: number; y0: number; top0: number; dm: number; dd: number; moved: boolean; finger: boolean; out?: boolean } | null>(null); // `out`: a to-do over the top row, where it has no time
  let tap: (() => void) | null = null; // what a finger's tap does, run on the click so nothing new comes under it
  $effect(() => keepStill(() => !!drag || !!pulled));
  // The block the offset applies to; it stays set after a drag so a cancel can glide back.
  let held = $state<{ id: string; i: number } | null>(null);
  const offset = new Spring({ x: 0, y: 0 }, { stiffness: 0.25, damping: 0.75 });
  let left0 = 0; // client x of the first day column, read when a drag starts

  const colAt = (x: number) => Math.max(0, Math.min(n - 1, Math.floor((x - left0) / colW)));

  /** It can be moved here. */
  const own = (ev: Laid) => (ev.kind ? ev.kind === "todo" : cal.writable(ev) && ev.whole);

  function grab(e: PointerEvent, ev: Laid, i: number, resize: boolean) {
    if (e.button !== 0) return;
    e.stopPropagation();
    const mine = own(ev);
    const [x, y] = [e.clientX, e.clientY];
    tap = null;
    if (e.pointerType === "touch") {
      tap = () => open(ev, i); // on the grip too: it can cover a short block
      if (mine) holdFirst(e, () => ((tap = null), lift(ev, i, resize, x, y, true)));
      return;
    }
    if (!mine) return open(ev, i);
    e.preventDefault();
    lift(ev, i, resize, x, y, false);
  }

  function lift(ev: Laid, i: number, resize: boolean, x: number, y: number, finger: boolean) {
    left0 = gridEl!.getBoundingClientRect().left + GUTTER;
    drag = { id: ev.id, i, resize, x0: x, y0: y, top0: main()!.scrollTop, dm: 0, dd: 0, moved: false, finger };
    held = resize ? null : { id: ev.id, i };
    cal.hold = true;
    offset.set({ x: 0, y: 0 }, { instant: true });
  }

  function pointermove(e: PointerEvent) {
    if (!drag) return;
    const dy = e.clientY - drag.y0 + main()!.scrollTop - drag.top0;
    if (Math.abs(dy) > 3 || Math.abs(e.clientX - drag.x0) > 3) drag.moved = true;
    const ev = cols[drag.i].find((x) => x.id === drag!.id);
    if (!drag.moved || !ev) return;
    const [s, en] = shift(ev.s, ev.e, dragged(dy, PX), drag.resize);
    drag.dm = drag.resize ? en - ev.e : s - ev.s;
    drag.dd = drag.resize ? 0 : colAt(e.clientX) - drag.i;
    drag.out = !drag.resize && ev.kind === "todo" && n > 1 && e.clientY < gridEl!.getBoundingClientRect().top - 6;
    // Track the pointer 1:1 in snapped steps; the spring only plays when a drag is cancelled.
    offset.set({ x: drag.dd * colW, y: drag.resize ? 0 : topOf(s, tall(s, en)) - topOf(ev.s, tall(ev.s, ev.e)) }, { instant: true });
  }

  function release(cancel: boolean) {
    const d = drag!;
    drag = null;
    cal.hold = false;
    if (cal.stale) queueMicrotask(cal.load); // after any write this drop starts, which then loads when done
    const ev = cols[d.i].find((x) => x.id === d.id);
    if (!cancel && d.out && ev?.due) {
      offset.set({ x: 0, y: 0 }, { instant: true });
      return void beside.place(ev.due, addDays(days[d.i], d.dd), null);
    }
    if (cancel || !ev || (!d.dm && !d.dd)) return void offset.set({ x: 0, y: 0 }, { instant: !d.moved });
    move(ev, d.i, d.dm, d.dd, d.resize);
  }

  function pointerup() {
    if (!drag) return;
    const d = drag;
    if (!d.moved) {
      release(true);
      const ev = cols[d.i].find((x) => x.id === d.id); // a press, on the lower edge too: that is half of a short block
      if (ev) open(ev, d.i);
      return;
    }
    release(false);
  }

  /** Moves by `dm` minutes and `dd` days, or with `resize` moves only the end. */
  function move(ev: Laid, i: number, dm: number, dd: number, resize: boolean) {
    const [s, e] = shift(ev.s, ev.e, dm, resize);
    offset.set({ x: 0, y: 0 }, { instant: true }); // the block's own position now holds the move
    if (s === ev.s && e === ev.e && !dd) return;
    const day = days[i];
    const to = addDays(day, dd);
    if (ev.due) return void beside.place(ev.due, to, s, e);
    const before = cal.events.find((x) => x.id === ev.id)!;
    // ev.e is padded to one step for drawing; a move keeps the real length. A resize sets the end the user sees.
    cal.update(
      ev.id,
      resize
        ? { ...before, end: atMinutes(day, e).toISOString() }
        : { ...before, start: atMinutes(to, s).toISOString(), end: atMinutes(to, minutesInDay(new Date(ev.end), day) + s - ev.s).toISOString() },
    );
  }

  async function keys(e: KeyboardEvent, ev: Laid, i: number) {
    const dm = e.key === "ArrowUp" ? -STEP : e.key === "ArrowDown" ? STEP : 0;
    const dd = e.key === "ArrowLeft" ? -1 : e.key === "ArrowRight" ? 1 : 0;
    if ((dm || (dd && !e.shiftKey && days[i + dd])) && own(ev)) {
      e.preventDefault();
      move(ev, i, dm, dd, !!dm && e.shiftKey);
      // The block now lives in another day's column, or behind another block of its day: keep the keyboard on it.
      await tick();
      gridEl?.querySelector<HTMLElement>(`[data-ev="${CSS.escape(ev.id)}"][data-i="${i + dd}"]`)?.focus();
    } else if (e.key === "Enter" || e.key === " " || ((e.key === "Delete" || e.key === "Backspace") && cal.writable(ev))) {
      e.preventDefault();
      open(ev, i);
    } else if (dm || dd) e.preventDefault(); // a block that cannot move still keeps the arrows from paging the view
  }

  // ---- The popover: create and edit ----

  let popH = $state(0); // the tallest the open card was: when it gets lower, as for "Delete which days?", its top stays
  let dayWas = 0; // the day of the open event before the card changed it
  let draftKey = $state(0); // a new popover for each open, not for each change inside it
  let by: Element | null = null; // what was pressed; a new event has its outline in the hours
  let picked = $state({ i: 0, s: 0 }); // where the popover opened; it stays there while quick add moves the times

  function open(ev: Block, i: number, s = minutesInDay(new Date(ev.start), days[i]), el: Element = gridEl!) {
    if (ev.kind === "gym") return void goto("/fitness");
    if (ev.due) return ontodo(ev.due, days[i], gridEl!.querySelector(`[data-ev="${CSS.escape(ev.id)}"]`) ?? gridEl!);
    if (cal.openPerson(ev, el) || ev.id.startsWith("tmp-")) return; // a tmp- one is still saving
    draftKey++;
    popH = 0;
    picked = { i, s: Math.max(0, s) };
    by = el === gridEl ? gridEl.querySelector(`[data-ev="${CSS.escape(ev.id)}"][data-i="${i}"]`) : el;
    draft = toDraft(ev);
    dayWas = +draft.date;
  }

  function fresh(i: number, s: number, e: number) {
    const to = cal.newCal();
    if (!to) return cal.cantNew();
    draftKey++;
    popH = 0;
    picked = { i, s };
    by = null;
    draft = newDraft(to.id, days[i], s, e);
  }

  /** A period of the user's own opens as its event, a trip in Travel. A holiday only says its name. */
  function openQuiet(q: Quiet<Ev>, d: Date, i: number, el: Element) {
    if (q.trip) goto(`/travel?trip=${encodeURIComponent(q.trip)}`);
    else if (q.events.length) open(instanceOn(q as { events: Ev[] } as Parameters<typeof instanceOn<Ev>>[0], d), i, 0, el);
  }
  /** A card beside the day opens its event here, at the top of what is on screen. */
  export function openCard(ev: Ev, el: Element) {
    open(ev, 0, 0, el);
  }

  /** A new event at the next free time today, or at 9:00 on the first day shown. */
  export function newNow(smooth = false) {
    const i = Math.max(0, todayIdx);
    const [s, e] = nextFree(cols[i], todayIdx >= 0 ? nowMin : 9 * 60);
    fresh(i, s, e);
    scrollTo(s, smooth);
  }

  async function save(d: Draft, gone = false) {
    if (!gone) draft = null;
    const old = !!d.id && cal.events.some((x) => x.id === d.id);
    const saved = await cal.save(d);
    if (saved && !days.some((x) => daysBetween(x, d.date) === 0) && (!old || dayWas !== +d.date)) cal.say(`${old ? "Moved" : "Added"} to ${label(d.date, { weekday: "long", day: "numeric", month: "long" })}.`);
    return saved;
  }

  // ---- Pull a to-do into the day: from its line in the top row, or from the list beside the hours ----

  let pulled = $state<{ due: Due; x0: number; y0: number; x: number; y: number; on: boolean; i: number; s: number } | null>(null);
  const longOf = (t: Due) => (t.time ? t.time.e - t.time.s : TODO_LEN);

  /** Starts on the press of a to-do's line. A finger holds first, so a swipe still scrolls. */
  export function pull(e: PointerEvent, due: Due) {
    if (e.button !== 0) return;
    const [x, y] = [e.clientX, e.clientY];
    const start = () => {
      left0 = gridEl!.getBoundingClientRect().left + GUTTER;
      pulled = { due, x0: x, y0: y, x, y, on: false, i: -1, s: 0 };
      cal.hold = true;
    };
    if (e.pointerType === "touch") holdFirst(e, start);
    else start();
  }
  function pullMove(e: PointerEvent) {
    if (!pulled) return;
    const p = pulled, r = gridEl!.getBoundingClientRect();
    [p.x, p.y] = [e.clientX, e.clientY];
    if (Math.hypot(p.x - p.x0, p.y - p.y0) > 5) p.on = true;
    const over = p.x > left0 && p.x < r.right && p.y > r.top && p.y < r.bottom;
    p.i = over ? colAt(p.x) : -1;
    p.s = Math.min(snap(minuteAt(p.y)), 1440 - longOf(p.due));
  }
  function pullEnd(cancel: boolean) {
    const p = pulled;
    if (!p) return;
    pulled = null;
    cal.hold = false;
    if (cal.stale) queueMicrotask(cal.load);
    if (!p.on) return;
    // The press was a drag: the click that follows it opens nothing.
    const eat = (e: MouseEvent) => e.stopPropagation();
    addEventListener("click", eat, { capture: true, once: true });
    setTimeout(() => removeEventListener("click", eat, true));
    if (!cancel && p.i >= 0) beside.place(p.due, days[p.i], p.s, p.s + longOf(p.due));
  }
  /** The next free half hour of the day, for a to-do that gets its time with a press. */
  export const freeFor = (d: Date, len = TODO_LEN) => {
    const i = Math.max(0, days.findIndex((x) => daysBetween(x, d) === 0));
    return nextFree(cols[i], daysBetween(d, clock) === 0 ? nowMin : 9 * 60, len);
  };

  const anchor = $derived.by(() => {
    const right = GUTTER + (picked.i + 1) * colW + 8;
    const left = right + POP <= gridW ? right : n === 1 ? gridW - POP - 12 : GUTTER + picked.i * colW - POP - 8;
    // The grid is short, so a tall popover may start above it, over the day names, but never above the card.
    return { left: Math.max(8, left), top: Math.max(8 - (gridEl?.offsetTop ?? 0), Math.min(py(picked.s), DAY_MIN * PX - popH - 8)) };
  });

  // ---- Click or drag on empty time to pick a range ----

  let sel = $state<{ i: number; a: number; b: number; at: number; y0: number } | null>(null);
  const minuteAt = (y: number) => Math.max(0, Math.min(1440, (y - gridEl!.getBoundingClientRect().top) / PX));

  let fingerDown = false;
  function slotDown(e: PointerEvent, i: number) {
    if (e.button !== 0) return;
    fingerDown = false;
    if (draft) return void (draft = null); // a click outside the popover closes it
    if (e.pointerType === "touch") return void (fingerDown = true); // the click decides: a swipe scrolls
    const m = minuteAt(e.clientY);
    sel = { i, a: snap(m), b: snap(m), at: m, y0: e.clientY };
  }

  // A finger's tap on empty time: an hour from the half hour under it.
  function slotTap(e: MouseEvent, i: number) {
    if (!fingerDown || e.target !== e.currentTarget) return;
    fingerDown = false;
    const box = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const near = nextTo(cols[i], (e.clientX - box.left) / box.width, e.clientY - box.top, PX, least);
    if (near) return open(near, i);
    const s = Math.min(Math.floor(minuteAt(e.clientY) / 30) * 30, 1440 - 60);
    fresh(i, s, s + 60);
  }

  function slotMove(e: PointerEvent) {
    if (sel && Math.abs(e.clientY - sel.y0) > 4) sel.b = snap(minuteAt(e.clientY));
  }

  function slotUp() {
    if (!sel) return;
    const { i, a, b, at } = sel;
    sel = null;
    if (a === b) {
      // A click: an hour from the half hour under the pointer.
      const s = Math.min(Math.floor(at / 30) * 30, 1440 - 60);
      return fresh(i, s, s + 60);
    }
    const s = Math.max(0, Math.min(a, b));
    fresh(i, s, Math.min(1440, Math.max(s + STEP, a < b ? b : a + STEP)));
  }

  const ghost = $derived.by(() => {
    if (pulled) return pulled.i < 0 ? null : { i: pulled.i, s: pulled.s, e: pulled.s + longOf(pulled.due) };
    if (sel) return sel.a === sel.b ? null : { i: sel.i, s: Math.min(sel.a, sel.b), e: Math.max(sel.a, sel.b, Math.min(sel.a, sel.b) + STEP) };
    if (draft && !draft.id && !draft.allDay && draft.e > draft.s) {
      const i = days.findIndex((d) => daysBetween(d, draft!.date) === 0);
      if (i >= 0) return { i, s: draft.s, e: Math.min(1440, draft.e) };
    }
    return null;
  });

  function keydown(e: KeyboardEvent) {
    if (e.key !== "Escape") return;
    if (pulled) pullEnd(true);
    else if (drag) release(true); // snap back
    else if (sel) sel = null;
    else if (draft) draft = null;
  }
</script>

<svelte:window
  onpointermove={(e) => (pointermove(e), slotMove(e), pullMove(e))}
  onpointerup={() => (pointerup(), slotUp(), pullEnd(false))}
  onpointercancel={() => (drag && release(true), pullEnd(true), (sel = null))}
  onkeydown={keydown}
  onpointerdown={(e) => draft && !(e.target as HTMLElement).closest(".popwrap, .ev, .bar, .qname, .col, .cal-new, .daycard, .selmenu") && (draft = null)}
/>

<div class="tg" class:one={n === 1} style:--n={n} style:--gutter="{GUTTER}px" bind:clientHeight={allH}>
  <!-- The quiet periods: calm bands over the whole height, behind everything. -->
  <div class="bands" data-strip aria-hidden="true">
    <div class="lay" data-pane>
      {#each tints as b (b.s)}
        <i class="band stretch" class:head={+b.q.from === +days[b.s]} class:tail={+b.q.to === +addDays(days[b.e - 1], 1)} style:--tone={b.q.tone} style:left="calc(100% * {b.s} / {n})" style:width="calc(100% * {b.e - b.s} / {n})"></i>
      {/each}
    </div>
  </div>

  <!-- One day needs no name row: the page title says it. -->
  {#if n > 1}
    <div class="head win" data-strip>
      <div class="days" data-pane>
      {#each days as d, i (d.getTime())}
        <button class="dname" class:today={i === todayIdx} class:on={tints.some((b) => i >= b.s && i < b.e)} data-day={ymd(d)} onclick={() => onday(d)}>
          <span class="dow">{label(d, { weekday: "short" })}</span>
          <span class="num">{d.getDate()}</span>
        </button>
      {/each}
      </div>
    </div>
    <div class="allday win" class:none={!over.lines && !tops.some((t) => t.length)} data-strip>
      <div class="days top" data-pane style:grid-template-rows={over.lines ? `repeat(${over.lines}, 26px) auto` : undefined}>
      {#each bands as b (b.run.key)}
        <svelte:element this={b.run.events.length || b.run.trip ? "button" : "span"} class="qname serif-i" role={b.run.events.length || b.run.trip ? undefined : "note"} style:--tone={b.run.tone}
          style:grid-column="{b.s + 1} / {b.e + 1}" style:grid-row={b.row + 1} onclick={(e: MouseEvent) => openQuiet(b.run, days[b.s], b.s, e.currentTarget as Element)}>{b.run.name}</svelte:element>
      {/each}
      {#each bars as b, k (b.run.key)}
        <button
          class="daybar bar planned"
          class:band={b.run.band}
          class:bday={b.run.kind === "birthday"}
          class:head={b.head}
          class:tail={b.tail}
          class:open={b.run.events.some((e) => e.id === draft?.id)}
          style:--cal={cal.runColor(b.run)}
          style:grid-column="{b.s + 1} / {b.e + 1}"
          style:grid-row={over.rows[k] + 1}
          onclick={(e) => open(instanceOn(b.run, days[b.s]), b.s, 0, e.currentTarget)}
        >
          {#if b.run.kind === "birthday"}<Mark is="cake" />{/if}<b>{b.run.name}</b>{#if b.head && runWhen(b.run)}<span class="when">{runWhen(b.run)}</span>{:else if !b.head && !b.tail}<span class="when">until {label(addDays(b.run.to, -1), { day: "numeric", month: "short" })}</span>{/if}
        </button>
      {/each}
      {#each tops as list, i}
        {@const room = rooms[i]}
        {@const out = fit.out[i]}
        {@const cut = out || list.length > room}
        {#if list.length || out}
          <div class="own" style:grid-column={i + 1} style:grid-row="{over.from[i] + 1} / {over.lines + 2}">
            {#each list.slice(0, cut ? room - 1 : room) as t ("due" in t ? t.due.key : t.gym)}
              {#if "due" in t}<TaskChip due={t.due} {beside} wrap={allH >= 600} pulling={pulled?.on && pulled.due.key === t.due.key} onopen={(el) => ontodo(t.due, days[i], el)} onpull={(e) => pull(e, t.due)} />
              {:else}<a class="plan" class:done={t.done} href="/fitness"><Mark is="gym" /><i>{t.gym}</i></a>{/if}
            {/each}
            {#if cut}<button class="more-tasks" onclick={() => onday(days[i])}>{room > 1 || out ? `${out + Math.max(0, list.length - room + 1)} more` : `${list.length} to do`}</button>{/if}
          </div>
        {/if}
      {/each}
      </div>
    </div>
  {/if}

  <div class="scroll nobar" bind:clientHeight={boxH}>
    <div class="grid" bind:this={gridEl} bind:clientWidth={gridW} style:height="{DAY_MIN * PX}px">
      {#each HOURS as h (h)}
        <div class="row" data-hour={h} style:top="{py(h * 60)}px">
          {#if h && h % labelled(PX) === 0}<span class="hour" class:under={todayIdx >= 0 && Math.abs(py(h * 60) - py(nowMin)) < 18}>{toHHMM(h * 60)}</span>{/if}
        </div>
      {/each}

      <div class="cols" data-strip><div class="lay" data-pane>
      {#each days as d, i (d.getTime())}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class="col" class:today={i === todayIdx} data-day={ymd(d)} style:left="calc(100% * {i} / {n})" onpointerdown={(e) => slotDown(e, i)} onclick={(e) => slotTap(e, i)}>
          {#each cols[i] as ev (ev.id)}
            {@const moving = drag?.id === ev.id && drag.i === i && drag.moved}
            {@const lift = held?.id === ev.id && held.i === i ? offset.current : null}
            {@const [s, en] = moving ? shift(ev.s, ev.e, drag!.dm, drag!.resize) : [ev.s, ev.e]}
            {@const h = tall(s, en)}
            {@const says = timesOn(ev, d)}
            {@const narrow = n > 1 && ev.cols > 1}
            {@const thin = ev.cols > (n > 1 ? 1 : 3)}<!-- room for the start only: "11:00", never "11:00 …" -->
            <div
              class="ev"
              class:planned={!ev.kind}
              class:short={h < 32}
              class:low={h < 48}
              class:narrow
              class:two={narrow && h >= 30}
              class:dragging={moving}
              class:lifted={drag?.finger && drag.id === ev.id && drag.i === i}
              class:todo={ev.kind === "todo"}
              class:gym={ev.kind === "gym"}
              class:done={ev.done}
              class:out={moving && drag!.out}
              class:fixed={!own(ev)}
              class:past={!ev.kind && new Date(ev.end) < clock}
              class:open={draft?.id === ev.id}
              data-ev={ev.id}
              data-i={i}
              style:--cal={colorOf(ev)}
              style:top="{topOf(ev.s, h)}px"
              style:height="{h}px"
              style:left="calc(100% * {ev.col / ev.cols})"
              style:width="calc(100% / {ev.cols} - 3px)"
              style:transform={lift ? `translate(${lift.x}px, ${lift.y}px)` : undefined}
              role="button"
              tabindex="0"
              aria-label="{ev.kind === 'gym' ? 'Gym plan: ' : ev.kind === 'todo' ? 'To do: ' : ''}{mark(ev.title).name}, {says.spoken}{ev.done ? ', done' : ''}"
              onpointerdown={(e) => grab(e, ev, i, false)}
              onclick={() => (tap?.(), (tap = null))}
              onkeydown={(e) => keys(e, ev, i)}
            >
              {#if ev.due}
                <button class="tick" role="checkbox" aria-checked={!!ev.done} aria-label="{ev.title}, done" onpointerdown={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()} onclick={(e) => (e.stopPropagation(), beside.tick(ev.due!))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg></button>
              {:else if ev.kind}<Mark is={ev.done ? "done" : "gym"} />{/if}
              <span class="ev-title">{mark(ev.title).name}</span>
              <!-- A short block beside another has room for its title only, in two lines when it is narrow. -->
              {#if moving || ev.cols === 1 || h >= (phone.current ? 52 : narrow ? 50 : 32)}
                <span class="ev-time">
                  {#if moving && drag!.out}No time{:else if moving}{#if drag!.dd}{label(addDays(d, drag!.dd), { weekday: "short" })}{" "}{/if}{toHHMM(s)} – {toHHMM(en)}{:else}{#each (h >= 32 && !thin ? says.full : says.short).split(/ (?=–)/) as part, k}{k ? " " : ""}<span>{part}</span>{/each}{#if n === 1 && !thin && own(ev)}{@const away = thereAt(ev.zone, new Date(ev.start))}{#if away}{" "}<span>· {away}</span>{/if}{/if}{/if}
                </span>
              {/if}
              {#if own(ev)}
                <span class="grip" aria-hidden="true" onpointerdown={(e) => grab(e, ev, i, true)}></span>
              {/if}
            </div>
          {/each}

          {#if ghost?.i === i}
            <div class="ev draft" class:short={py(ghost.e) - py(ghost.s) < 34} style:top="{py(ghost.s)}px" style:height="{Math.max(least, py(ghost.e) - py(ghost.s) - 2)}px">
              <span class="ev-title">{pulled ? pulled.due.name : draft?.title.trim() || "New event"}</span>
              <span class="ev-time">{toHHMM(ghost.s)} – {toHHMM(sel || pulled ? ghost.e : draft?.e ?? ghost.e)}</span>
            </div>
          {/if}

          {#if i === todayIdx}
            <div class="now" style:transform="translateY({py(nowMin)}px)" aria-hidden="true"></div>
          {/if}
        </div>
      {/each}
      </div></div>

      {#if todayIdx >= 0}
        <span class="now-at" style:transform="translateY({py(nowMin)}px)" aria-hidden="true">{toHHMM(nowMin)}</span>
      {/if}

      {#if cal.phase === "loading"}
        <div class="ghost-ev" style:top="{py(9 * 60)}px" style:height="{py(10.5 * 60) - py(9 * 60)}px"></div>
      {/if}

      <!-- One keyed list, not #if and #key inside each other: only so does the card move in and out. -->
      {#each draft && cal.phase === "ready" ? [draftKey] : [] as k (k)}
        <div class="pop-at" style:left="{anchor.left - 12}px" style:width="{POP + 24}px">
          <EventPopover
            bind:draft={() => draft!, (d) => (draft = d)}
            bind:height={() => popH, (h) => (popH = Math.max(popH, h))}
            calendars={cal.calendars}
            readOnly={!!draft?.id && !cal.calendars.find((c) => c.id === draft!.calendar_id)?.writable}
            top={anchor.top}
            by={() => by ?? gridEl?.querySelector(".ev.draft")}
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
<!-- What the pointer carries until it is over the hours. -->
{#if pulled?.on && pulled.i < 0}<span class="carry float" style:transform="translate({pulled.x + 10}px, {pulled.y - 14}px)" aria-hidden="true" use:portal>{pulled.due.name}</span>{/if}

<style>
  /* The lines are made of the ink, so they show on every ground: the card, a period of any colour, today, light, dark and Glass. */
  .tg { --line: color-mix(in oklab, var(--ink) 12%, transparent); position: relative; isolation: isolate; display: flex; flex-direction: column; flex: 1; }
  .win { margin-left: var(--gutter); position: relative; }
  .lay { position: absolute; inset: 0; } /* not "pane": that name is a card of glass in the look */

  /* It reaches to the card's own edges, and is round only where it really starts and ends. */
  .bands { position: absolute; z-index: -1; left: var(--gutter); right: 0; top: calc(0px - var(--card-top, 14px)); bottom: calc(0px - var(--card-foot, 4px)); pointer-events: none; }
  i.band { position: absolute; inset-block: 0; } /* only the <i>: a repeated bar has the class "band" too */
  i.band.head { border-top-left-radius: 14px; }
  i.band.tail { border-top-right-radius: 14px; }
  .qname {
    justify-self: start; min-width: 0; max-width: 100%; min-height: 26px; padding: 0 12px; border-radius: 999px;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-align: left; font-size: 19px; line-height: 26px;
    color: color-mix(in oklab, var(--tone) 55%, var(--ink));
  }
  @media (hover: hover) and (pointer: fine) { button.qname:hover { background: color-mix(in oklab, var(--tone) 14%, transparent); } }
  .scroll { flex: 1 1 0; min-height: 0; } /* the hours take what is left of the window */

  .days { display: grid; grid-template-columns: repeat(var(--n), minmax(0, 1fr)); }
  div.head { padding-bottom: 8px; } /* a bar that starts in view has the class "head" too */
  .dname {
    display: flex; align-items: center; justify-content: center; gap: 6px;
    min-height: 36px; border-radius: 10px;
    transition: background-color 150ms var(--ease-out), transform 160ms var(--ease-out);
  }
  button.dname:active { transform: scale(0.97); }
  @media (hover: hover) and (pointer: fine) {
    button.dname:hover { background: var(--hover); }
  }
  .dow { font-size: 12px; font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--ink-faint); }
  .num {
    min-width: 30px; height: 30px; padding: 0 4px; border-radius: 999px;
    display: grid; place-items: center;
    font-size: 17px; font-weight: 600; font-variant-numeric: tabular-nums;
  }
  .dname.on .dow { color: var(--ink); } /* on the colour of a stretch */
  .dname.today .dow { color: var(--accent); }
  .dname.today .num { background: var(--accent); color: var(--accent-ink); }

  .top { gap: 3px 0; }
  .own { min-width: 0; display: grid; grid-template-columns: minmax(0, 1fr); grid-auto-rows: minmax(26px, auto); align-content: start; gap: 3px; }
  .allday { padding-bottom: 8px; border-bottom: 1px solid var(--line); }
  .allday.none { padding: 0; }
  .allday :global(.task:not(.wrap)) { --box: 21px; --ring: 12px; font-size: 11.5px; }
  .allday :global(.task .t) { padding-right: 4px; }
  /* Look: bar.css, the same as in month view. */
  .bar { height: 26px; font-size: 12px; line-height: 26px; }
  .bday { gap: 5px; font-weight: 600; }
  /* The gym plan: a dashed outline and slanted words, so nobody takes it for an event. */
  .plan { display: flex; align-items: center; gap: 6px; min-width: 0; margin: 0 3px; padding: 4px 8px; border-radius: var(--radius-sm); border: 1.5px dashed color-mix(in oklab, var(--ring-3) 60%, var(--glass-solid)); color: var(--ink); text-decoration: none; font-size: 12px; line-height: 14px; }
  .plan i { min-width: 0; padding-bottom: 2px; margin-bottom: -2px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .plan.done { opacity: 0.65; }
  .more-tasks { justify-self: start; align-self: center; margin-left: 3px; padding: 4px 8px; font-size: 11.5px; color: var(--ink-soft); border-radius: 999px; }
  .more-tasks:hover { background: var(--hover); color: var(--ink); }

  .grid { position: relative; }

  /* The lines start after the gutter, so the hour labels need no ground of their own. */
  .row { position: absolute; left: var(--gutter); right: 0; height: 0; border-top: 1px solid var(--line); }
  .row:first-child { border-top-color: transparent; }
  .hour.under { visibility: hidden; } /* the "now" time sits on it */
  .hour {
    position: absolute; left: calc(0px - var(--gutter)); top: -8px;
    width: calc(var(--gutter) - 10px);
    padding-right: 8px; text-align: right;
    font-size: 12px; color: var(--ink-faint);
    font-variant-numeric: tabular-nums;
  }

  .cols { position: absolute; inset: 0 0 0 var(--gutter); }
  .col {
    position: absolute; top: 0; bottom: 0;
    width: calc(100% / var(--n));
    border-left: 1px solid var(--line);
    cursor: cell;
  }
  /* Today's tint is its own layer, so it has round ends and the hour lines' left edge stays straight. */
  .col.today::before { content: ""; position: absolute; inset: 2px 1px; border-radius: var(--radius-sm); background: color-mix(in oklab, var(--accent) 3%, transparent); pointer-events: none; }

  .ev {
    position: absolute;
    display: flex; flex-direction: column; gap: 1px;
    padding: 3px 8px;
    overflow: hidden;
    border-radius: var(--radius-sm);
    cursor: grab;
    touch-action: manipulation; /* a swipe over it scrolls; a hold picks it up, see finger.ts */
    user-select: none;
    z-index: 1;
    margin-left: 2px;
  }
  .ev::after {
    content: ""; position: absolute; inset: 0;
    background: var(--cal); opacity: 0; pointer-events: none;
    transition: opacity 160ms var(--ease);
  }
  .ev:hover::after { opacity: 0.1; }
  .ev.open { outline: 1.5px solid var(--cal); outline-offset: -1.5px; }
  .ev:focus-visible { outline-offset: 1px; z-index: 2; }
  .ev.past { opacity: 0.7; }
  .ev.fixed { cursor: pointer; }
  @media (pointer: coarse) { .ev.short .grip { display: none; } } /* a finger means to move a short block */
  .ev.lifted { z-index: 3; scale: 1.03; box-shadow: var(--shadow); }
  .ev.dragging { cursor: grabbing; z-index: 3; opacity: 1; box-shadow: var(--shadow); will-change: transform; }
  /* One line: title and time. What has no room wraps out of sight as a whole, so no time is cut in the middle. */
  .ev.short { z-index: 2; border-radius: 999px; flex-flow: row wrap; align-items: baseline; align-content: flex-start; gap: 24px 6px; padding-top: 1px; padding-bottom: 1px; font-size: 11.5px; line-height: 14px; }
  /* Small and dense so a title fits a week column; a tall block lets it wrap to a second line. */
  .ev-title { flex: none; font-size: 11.5px; line-height: 14px; font-weight: 600; overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow-wrap: normal; }
  .ev.low .ev-title { -webkit-line-clamp: 1; line-clamp: 1; } /* no room for two lines and the time */
  .ev.short .ev-title { flex: none; max-width: 100%; display: block; padding-bottom: 1px; margin-bottom: -1px; white-space: nowrap; text-overflow: ellipsis; } /* a shrink under one pixel already cut it */
  .ev.short .ev-time { display: contents; }
  /* A part of the time that has no room, the end or all of it, wraps out of sight as a whole. */
  .ev-time { flex: none; max-width: 100%; display: flex; flex-wrap: wrap; align-content: flex-start; column-gap: 0.3em; height: 14px; font-size: 11px; line-height: 14px; color: var(--ink); font-variant-numeric: tabular-nums; white-space: nowrap; overflow: hidden; } /* a softer ink is under 4.5:1 on the strong fills of dark */
  .ev:not(.short) .ev-time::before { content: ""; height: 14px; margin-right: -0.3em; } /* the first line is never empty, so the first part can leave it too */
  /* Beside another one in the week: all the room is for the letters. Dots would take the place of two of them. */
  .ev.narrow { padding-left: 4px; padding-right: 1px; letter-spacing: -0.02em; }
  .ev.narrow .ev-title { display: block; max-height: 15px; text-overflow: clip; }
  .ev.narrow.two { border-radius: var(--radius-sm); }
  .ev.narrow.two .ev-title { max-height: 29px; white-space: normal; }
  .grip { position: absolute; left: 0; right: 0; bottom: 0; height: 8px; cursor: ns-resize; }
  .ev.short .grip { height: 5px; }
  .grip::after {
    content: ""; position: absolute; left: 50%; bottom: 3px;
    width: 18px; height: 2px; margin-left: -9px; border-radius: 2px;
    background: var(--cal); opacity: 0;
    transition: opacity 160ms var(--ease);
  }
  .ev:hover .grip::after { opacity: 0.7; }

  /* A to-do is an outline with a round tick, the gym plan a dashed one with slanted words. Only an event is a full block. */
  .ev.todo, .ev.gym { flex-flow: row wrap; align-content: flex-start; align-items: center; gap: 1px 6px; background: var(--glass-solid); padding-left: 6px; } /* the tone of the card, not see-through: the hour lines stop behind the words */
  .ev.todo { border: 1.5px solid color-mix(in oklab, var(--todo, var(--accent)) 55%, var(--glass-solid)); }
  .ev.gym { border: 1.5px dashed color-mix(in oklab, var(--cal) 60%, var(--glass-solid)); background: color-mix(in oklab, var(--cal) 6%, var(--glass-solid)); font-style: italic; }
  .ev.todo .ev-title, .ev.gym .ev-title { flex: 0 1 auto; min-width: 0; max-width: calc(100% - 24px); -webkit-line-clamp: 1; line-clamp: 1; }
  .ev.todo.short, .ev.gym.short { padding-top: 0; padding-bottom: 0; }
  .ev.done { opacity: 0.65; }
  .ev.todo.done .ev-title { text-decoration: line-through; }
  .ev.out { opacity: 0.55; }
  .tick { position: relative; flex: none; width: 16px; height: 16px; border-radius: 50%; display: grid; place-items: center; border: 1.5px solid var(--todo, var(--accent)); color: transparent; }
  .tick::after { content: ""; position: absolute; inset: -6px; } /* the press is bigger than the ring */
  .tick svg { width: 10px; fill: none; stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  .done > .tick { background: var(--todo, var(--accent)); color: var(--todo-ink, var(--accent-ink)); }
  .carry { position: fixed; left: 0; top: 0; z-index: 95; max-width: 220px; padding: 6px 14px; border-radius: 999px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13px; font-weight: 600; pointer-events: none; }

  .draft {
    left: 0; right: 3px;
    background: color-mix(in oklab, var(--accent) 9%, var(--card)); /* solid: it can lie over a block with words of its own */
    border: 1.5px dashed var(--accent);
    box-shadow: none;
    pointer-events: none; z-index: 3;
  }
  .draft .ev-title { color: var(--ink-soft); font-weight: 500; }

  .now {
    position: absolute; left: -4px; right: 0; top: 0;
    height: 2px; margin-top: -1px;
    background: var(--ring-1);
    pointer-events: none;
    z-index: 1; /* under a block of one line: it would cross out its title */
  }
  .now::before {
    content: ""; position: absolute; left: 0; top: -3px;
    width: 8px; height: 8px; border-radius: 50%;
    background: var(--ring-1);
  }
  .now-at {
    position: absolute; left: 0; top: -9px; z-index: 2;
    width: calc(var(--gutter) - 8px);
    text-align: center;
    padding: 1px 0; border-radius: 999px;
    font-size: 12px; font-weight: 600; line-height: 16px;
    color: var(--accent-ink); background: var(--ring-1);
    font-variant-numeric: tabular-nums;
    pointer-events: none;
  }

  .ghost-ev {
    position: absolute; left: calc(var(--gutter) + 4px); width: calc((100% - var(--gutter)) / var(--n) - 8px);
    border-radius: var(--radius-sm);
    background: var(--bg-deep);
    animation: breathe 1.4s var(--ease) 5 alternate;
  }
  @keyframes breathe { from { opacity: 0.5; } to { opacity: 1; } }

  .pop-at { position: absolute; top: 0; height: 0; z-index: 6; }
</style>
