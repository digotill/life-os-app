<!-- The calendar: one page for the day, the week, the month and the year, and Details, one list by date with a button for each kind. It answers: when is what?
     The tabs of the page go between them (ui/PageTabs.svelte), also with a scroll over them, with Ctrl and a scroll anywhere, and with two
     fingers. -->
<script lang="ts">
  import { fmtDate, newZone } from "$lib/fmt";
  import { onMount, tick, untrack } from "svelte";
  import { onNavigate } from "$app/navigation";
  import { fade } from "svelte/transition";
  import { midnight, addDays, addMonths, weekRange, ymd } from "../calendar-time";
  import { keepFresh } from "$lib/lists.svelte";
  import { opensAt } from "$lib/shell/new.svelte";
  import { parse } from "$lib/plan-logic";
  import { todoList } from "$lib/plan-lists.svelte";
  import { phone } from "$lib/phone";
  import { Beside, type Due } from "./beside.svelte";
  import BirthdayCard from "./BirthdayCard.svelte";
  import DaySide from "./DaySide.svelte";
  import { keepDay, pickedDay } from "./day";
  import type { Draft } from "./EventPopover.svelte";
  import { swipeAcross } from "./finger";
  import { cardOn, home, look } from "./home.svelte";
  import Details from "./Details.svelte";
  import { colorId } from "./kinds";
  import Legend from "./Legend.svelte";
  import MonthGrid from "./MonthGrid.svelte";
  import PhoneCalendar from "./PhoneCalendar.svelte";
  import { CalendarStore } from "./store.svelte";
  import { Strip } from "./strip";
  import TimeGrid from "./TimeGrid.svelte";
  import TodoCard from "./TodoCard.svelte";
  import { Turn, turnIn } from "./turn";
  import { loads, stepOf, wheelSteps, wider, yearFrom, type CalView } from "./view";
  import YearView from "./YearView.svelte";
  import { zone } from "./zone";
  import { closes } from "$lib/shell/first.svelte";
  import { leaves } from "$lib/shell/keep.svelte";
  import { atOnce } from "$lib/ui/glides";
  import { drawn } from "$lib/motion";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import { pop } from "$lib/ui/pop";
  import { room } from "$lib/ui/room";
  import { prefs } from "$lib/prefs.svelte";

  let { view, onview, fresh = false, onfresh }: {
    view: CalView;
    /** The page changes its address; `view` follows. A tab changes the address by itself. */
    onview: (v: CalView) => Promise<unknown> | void;
    /** "+ New" of the top bar opened the page: a new event starts when the calendar is there. */
    fresh?: boolean; onfresh?: () => void;
  } = $props();

  const KEYS = [
    ["D  W  M  Y  E", "Day, week, month, year or details"],
    ["Ctrl and scroll", "The next wider or narrower one; also a scroll over Day, Week, Month, Year"],
    ["Scroll", "The next day, week or month"],
    ["T", "Today; again scrolls to now"],
    ["J  K  or  →  ←", "Next or previous"],
    ["C", "New event"],
    ["↑  ↓", "Move the focused event 15 minutes; Shift resizes"],
    ["←  →", "Move the focused event a day (week view)"],
    ["Enter", "Open the focused event"],
    ["Esc", "Close, or cancel a drag"],
    ["?", "This list"],
  ];

  // The day survives a change of the view, so a press on a date of the month opens that day.
  let day = $state(pickedDay());
  $effect(() => keepDay(day));
  opensAt("day", (d) => { if (/^\d{4}-\d\d-\d\d$/.test(d)) day = midnight(parse(d)); }); // a birthday at the bell and in Jarvis
  let clock = $state(new Date());
  let whole = $state(false); // Year: January to December, else the next 12 months
  let draft = $state<Draft | null>(null);
  let todo = $state<{ due: Due; day: Date; by: Element } | null>(null);
  let sheet = $state(false);
  let grid = $state<TimeGrid>();
  let month = $state<MonthGrid>();
  let mobile = $state<PhoneCalendar>();
  let year = $state<YearView>();
  const list = $derived(phone.current && (view === "week" || view === "month")); // seven columns are too thin on a phone
  const hours = $derived(!list && (view === "day" || view === "week"));

  const start = $derived(yearFrom(day, clock, whole));
  const range = () => loads(view, day, clock, whole);
  const cal = new CalendarStore(range);
  const beside = new Beside(cal, range);
  const rangeKey = $derived(range().map((d) => d.getTime()).join());
  $effect(() => { rangeKey; untrack(cal.load); });
  keepFresh(todoList);
  beside.load();
  look(); // also when the events are here: what OneDrive kept twice can change
  // On a new day the page that stood on today goes along. Another day that was picked stays, and an event that is being made keeps its day.
  let today = ymd(new Date()), at = zone();
  /** Another time zone while the window cannot start afresh (zone.ts): the day on screen is a midnight of the old one, a day early
   *  here. An open card has the old hours: it closes, and its words wait for the next one. */
  function landed() {
    if (zone() === at) return;
    at = zone();
    newZone();
    draft = todo = cal.birthday = null;
    [clock, day] = [new Date(), pickedDay()];
    today = ymd(clock);
  }
  $effect(() => {
    const t = setInterval(() => {
      landed();
      clock = new Date();
      const now = ymd(clock);
      if (now === today || draft) return;
      if (ymd(day) === today) day = midnight(clock);
      today = now;
    }, 30_000);
    const stop = cal.live();
    return () => { clearInterval(t); stop(); };
  });

  const days = $derived(view === "day" ? [day] : Array.from({ length: 7 }, (_, i) => addDays(weekRange(day)[0], i)));
  const gate = $derived(cal.phase === "not set up" || cal.phase === "not signed in");

  // ---- From view to view ----

  let box = $state<HTMLElement>();
  const grows = new Turn();
  type Asks = { v: CalView; seen: boolean; to: Date; done: () => void };
  let views = 0, shows = untrack(() => view), asks: Asks | undefined; // shows: the view that stands. asks: the page itself wants another one
  /** `seen`: a mouse or a finger asked for it, so it moves. A key changes at once. `to`: the day it opens on, when that is another one. */
  function setView(v: CalView, seen = false, to = day): Promise<void> {
    if (v === view) { draft = null; todo = cal.birthday = null; day = to; return Promise.resolve(); }
    return new Promise((done) => { asks = { v, seen, to, done }; void onview(v); });
  }
  async function moves(from: CalView, v: CalView, seen: boolean, to: Date) {
    const mine = ++views;
    draft = null;
    todo = cal.birthday = null;
    strip.stop();
    if (seen && box) grows.hold(box, from, v, to); else grows.stop();
    day = to;
    atOnce(); // one move only: ui/glides.ts leaves this change alone
    await tick();
    if (seen && phone.current) await new Promise(requestAnimationFrame); // Day scrolls to now first (TimeGrid): only then does each box stand where it stays
    if (mine === views && seen && box) grows.go(box, view, day);
  }
  // The address is new, by the page itself, a tab or Back, and the old view still stands. A page that comes back on another view shows it at once.
  let back = false;
  leaves(() => () => { back = true; setTimeout(() => (back = false)); });
  $effect.pre(() => {
    const v = view;
    untrack(() => {
      if (v === shows) return;
      const from = shows, mine = asks?.v === v ? asks : undefined;
      shows = v;
      asks = undefined;
      void moves(from, v, mine ? mine.seen : !back && !document.activeElement?.matches(".tab:focus-visible"), mine?.to ?? day).then(mine?.done);
    });
  });
  // By a mouse or a finger the old view begins to go at the press, and the next one is built after that is on the screen.
  onNavigate(({ from, to }) => {
    const v = to?.params?.view;
    if (!box?.checkVisibility() || from?.route.id !== to?.route.id || !v || v === view) return;
    if (!(asks ? asks.seen : !document.activeElement?.matches(".tab:focus-visible"))) return;
    grows.lead(box);
    return drawn();
  });
  const roll = wheelSteps();
  function wheel(e: WheelEvent) {
    e.preventDefault();
    if (cal.hold) return;
    const dir = roll(e.deltaY, e.timeStamp), v = dir && wider(view, dir);
    if (v) setView(v, true);
  }
  onMount(() => {
    // Ctrl and a scroll, or a scroll over the tabs. Not passive: the window itself would grow else.
    const ctrl = (e: WheelEvent) => { if (e.ctrlKey && !e.defaultPrevented) wheel(e); };
    const tabs = (e: WheelEvent) => { if (!e.defaultPrevented && (e.target as Element).closest?.(".subs")?.querySelector('[data-sub="/calendar/week"]')) wheel(e); };
    window.addEventListener("wheel", tabs, { passive: false });
    // Two fingers: together is wider, apart is narrower.
    let wide = 0;
    const far = (t: TouchList) => Math.hypot(t[0].clientX - t[1].clientX, t[0].clientY - t[1].clientY);
    const down = (e: TouchEvent) => (wide = e.touches.length === 2 ? far(e.touches) : 0);
    const move = (e: TouchEvent) => {
      if (e.touches.length !== 2 || !wide || cal.hold) return;
      const r = far(e.touches) / wide;
      if (r < 1.35 && r > 0.72) return;
      wide = 0;
      const v = wider(view, r > 1 ? -1 : 1);
      if (v) setView(v, true);
    };
    // A plain scroll turns the page, where nothing under the mouse can scroll by itself.
    const turns = wheelSteps(50, 420);
    const plain = (e: WheelEvent) => {
      if (e.ctrlKey || e.shiftKey || e.defaultPrevented || !prefs.calScroll || list || !["day", "week", "month"].includes(view) || cal.hold || draft || todo || cal.birthday) return;
      const at = e.target as Element;
      if (!at.closest?.("[data-body]")) return;
      for (let n: Element | null = at; n; n = n.parentElement) if (n.scrollHeight > n.clientHeight + 1 && /auto|scroll/.test(getComputedStyle(n).overflowY)) return;
      const dir = turns(Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY, e.timeStamp);
      if (dir) go(dir, true);
    };
    box!.addEventListener("wheel", plain, { passive: true });
    box!.addEventListener("wheel", ctrl, { passive: false });
    box!.addEventListener("touchstart", down, { passive: true });
    box!.addEventListener("touchmove", move, { passive: true });
    return () => { window.removeEventListener("wheel", tabs); strip.stop(); grows.stop(); };
  });

  // ---- From day to day ----

  const strip = new Strip();
  /** Changes the day. `seen`: by a mouse or a finger, so the new days come in from their side. */
  function turn(to: Date, dir: number, seen: boolean) {
    draft = null;
    todo = cal.birthday = null;
    grows.stop();
    atOnce(); // one move only: the strip, or the slide
    const change = () => { day = to; return tick(); };
    if (!seen || !dir || !box) { strip.stop(); return change(); }
    // The hours and the month run on a strip. A list and the year slide in.
    if (box.querySelector("[data-strip]")) strip.run(box, dir, change);
    else change();
    return tick().then(() => turnIn(box!.querySelectorAll<HTMLElement>("[data-turn]"), dir));
  }
  /** The day that was picked under the title. */
  const jump = (v: string) => { const to = midnight(parse(v)); turn(to, Math.sign(+to - +day), true); };
  const go = (dir: number, seen = false) => { if (view !== "details") turn(stepOf(view, day, dir), dir, seen); };
  async function goToday(e?: MouseEvent) {
    const now = midnight(new Date()), from = +range()[0];
    clock = new Date();
    const dir = +loads(view, now, clock, whole)[0] - from || (view === "day" ? +now - +day : 0);
    await turn(now, dir, !!e?.detail);
    grid?.scrollToNow();
  }
  closes(() => draft || todo || cal.birthday || sheet || whole || (cal.phase === "ready" && +day !== +midnight(new Date())), () => { draft = todo = cal.birthday = null; sheet = whole = false; return goToday({ detail: 1 } as MouseEvent); });
  const openDay = (d: Date) => setView("day", true, midnight(d));
  const openMonth = (d: Date) => setView("month", true, midnight(d));
  async function create(smooth = false) {
    if (cal.phase !== "ready") return;
    if (view === "year" || view === "details") await setView("week"); // a new event needs its hours
    if (list) mobile?.newNow();
    else if (view === "month") month?.newNow();
    else grid?.newNow(smooth);
  }
  $effect(() => {
    if (cal.phase === "ready" && fresh) untrack(() => { create(true); onfresh?.(); });
  });
  $effect(() => { if (cal.birthday) draft = null; });
  const openTodo = (due: Due, on: Date, by: Element) => { draft = null; todo = { due, day: on, by }; };
  const freeFor = (d: Date): [number, number] => grid?.freeFor(d) ?? [9 * 60, 9 * 60 + 30];
  // The line can change under its card: the card then speaks of the line as it is.
  const todoNow = $derived(todo && ([...beside.due.values()].flat().find((t) => t.key === todo!.due.key) ?? todo.due));

  function keydown(e: KeyboardEvent) {
    if (e.ctrlKey || e.metaKey || e.altKey || e.defaultPrevented || cal.hold || draft || todo || cal.birthday) return; // a card is open: its keys are its own
    if ((e.target as HTMLElement).closest("input, textarea, select, [contenteditable], .selmenu")) return;
    if (e.key === "Escape") return void (sheet ? (sheet = false) : year?.unlight());
    const act: Record<string, () => void> = {
      d: () => setView("day"),
      w: () => setView("week"),
      m: () => setView("month"),
      y: () => setView("year"),
      e: () => setView("details"),
      t: () => goToday(),
      j: () => go(1),
      ArrowRight: () => go(1),
      k: () => go(-1),
      ArrowLeft: () => go(-1),
      c: () => create(),
      "?": () => (sheet = !sheet),
    };
    const key = e.key.length === 1 ? e.key.toLowerCase() : e.key; // Caps Lock changes nothing
    if (!act[key]) return;
    e.preventDefault();
    if (key !== "?") sheet = false;
    act[key]();
  }

  const fmt = (d: Date, o: Intl.DateTimeFormatOptions) => fmtDate(d, o);
  const span = $derived.by(() => {
    const [a, b] = [days[0], days.at(-1)!], long = (d: Date) => fmt(d, { month: "long" });
    return a.getMonth() === b.getMonth() ? [`${a.getDate()} to ${b.getDate()}`, long(b)] : [`${a.getDate()} ${fmt(a, { month: "short" })} to`, `${b.getDate()} ${fmt(b, { month: "short" })}`];
  });
  const far = $derived(days[0].getFullYear() !== clock.getFullYear() && days.at(-1)!.getFullYear() !== clock.getFullYear() ? ` ${days[0].getFullYear()}` : "");
</script>

<svelte:window
  onkeydown={keydown}
  onfocus={() => { landed(); beside.again(); look(); }}
  onpointerdown={(e) => sheet && !(e.target as HTMLElement).closest(".sheet, .keys") && (sheet = false)}
/>

<div class="calpage" style:--born={prefs.calColors[colorId("birthdays")]} style:--todo={prefs.calColors[colorId("tasks")]} style:--todo-ink={prefs.calColors[colorId("tasks")] && "#fff"} class:fill={(view === "month" && !list) || (gate && view !== "year" && view !== "details")} class:hours={hours && !gate} bind:this={box} use:swipeAcross={{ turn: (d) => go(d, true), busy: () => cal.hold }}>
  <header class="page-head rise">
    <h1 class="page-title" class:goes={view !== "details"}>
      {#if view === "details"}
        In your calendar
      {:else if view === "week"}
        {span[0]} <span class="serif-i">{span[1]}{far}</span>
      {:else if view === "month"}
        {fmt(day, { month: "long" })} <span class="serif-i">{day.getFullYear()}</span>
      {:else if view === "day"}
        {fmt(day, { weekday: "short" })} <span class="serif-i">{fmt(day, { day: "numeric", month: "long" })}{far}</span>
      {:else if whole}
        The year <span class="serif-i">{start.getFullYear()}</span>
      {:else if start <= clock && addMonths(start, 12) > clock}
        The next 12 months
      {:else}
        {fmt(start, { month: "short", year: "numeric" })} to <span class="serif-i">{fmt(addMonths(start, 11), { month: "short", year: "numeric" })}</span>
      {/if}
      {#if view !== "details"}<svg class="down" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6.2L8 10l4-3.8" /></svg><input class="jump" readonly required data-date use:dateField={[ymd(day), jump]} aria-label="Go to a day" />{/if}
    </h1>
    <div class="tools" class:lone={view === "details"}>
      {#if view !== "details"}
      <button class="arrow" aria-label="Previous {view}" onclick={(e) => go(-1, !!e.detail)}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>
      </button>
      <button class="pill" onclick={goToday}>Today</button>
      <button class="arrow" aria-label="Next {view}" onclick={(e) => go(1, !!e.detail)}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5L10.5 8 6 12.5" /></svg>
      </button>
      {/if}
      <button class="new cal-new" disabled={cal.phase !== "ready"} onclick={() => create(true)}>
        <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M6 2v8M2 6h8" /></svg>
        New
      </button>
    </div>
  </header>

  {#if gate && !(view === "details" && cardOn())}<p class="nocal rise" style="--d: 30ms">There is no calendar here yet. {#if view !== "details"}<a href="/calendar/details">Set it up</a>{/if}</p>{/if}
  {#if home.own && home.twice.length}
    <section class="card gatecard twice scrolls whole rise" role="status" style="--d: 30ms">{#each home.twice as l (l)}<p>{l}</p>{/each}</section>
  {/if}
  {#if view === "details"}
    <div data-body class="rise" style="--d: 60ms"><Details bind:draft {cal} {beside} {clock} {gate} onday={openDay} /></div>
  {:else if gate && view !== "year"}
    <!-- the line above is all there is -->
  {:else if view === "year"}
    <div data-body class="rise" style="--d: 60ms"><YearView bind:this={year} bind:whole {cal} {beside} {start} {day} {clock} {gate} onday={openDay} onmonth={openMonth} /></div>
  {:else if list}
    <div class="body rise" data-body data-turn style="--d: 60ms">
      <PhoneCalendar bind:this={mobile} bind:draft bind:day {cal} {beside} month={view === "month"} {clock} onday={openDay} ontodo={openTodo} />
    </div>
  {:else if view === "month"}
    <div class="body rise" data-body style="--d: 60ms">
      <MonthGrid bind:this={month} bind:draft {cal} {beside} {day} {clock} onday={openDay} ontodo={openTodo} />
    </div>
  {:else}
    <div class="timewrap" class:beside={view === "day"} data-body>
      <section class="card body timecard rise" data-room style="--d: 60ms">
        <TimeGrid bind:this={grid} bind:draft {cal} {beside} {days} {clock} onday={openDay} ontodo={openTodo} />
      </section>
      {#if view === "day"}
        <aside class="side rise nobar" style="--d: 90ms" aria-label="All day and to-dos">
          <div class="cards" data-turn>
            {#key day.getTime()}
              <DaySide {cal} {beside} {day} {clock} open={draft?.id} onevent={(ev, el) => grid?.openCard(ev, el)} ontodo={openTodo} onpull={(e, t) => grid?.pull(e, t)} />
            {/key}
          </div>
        </aside>
      {/if}
    </div>
  {/if}

  <footer class="foot" class:under={view === "details"}>
    {#if cal.phase === "ready"}
      {#if view !== "details"}<Legend {cal} />{/if}
      {#if cal.offline}<button class="chip" onclick={cal.load}>{cal.offlineNote}</button>{:else if cal.unread}<button class="chip" onclick={cal.load}>Your events could not be read · Try again</button>{/if}
    {/if}
    <div class="keys-at">
      <button class="keys" aria-expanded={sheet} onclick={() => (sheet = !sheet)}>Keys</button>
      {#if sheet}
        <div class="sheet float" role="dialog" aria-label="Keyboard shortcuts" use:room transition:pop>
          {#each KEYS as [k, what] (k)}
            <span class="k">{k}</span><span>{what}</span>
          {/each}
        </div>
      {/if}
    </div>
  </footer>

  {#if cal.note}
    <p class="note" role="status" transition:fade={{ duration: 150 }}>{cal.note}</p>
  {/if}
</div>

{#each todo && todoNow ? [todo] : [] as t (t)}
  <TodoCard due={todoNow!} day={t.day} by={t.by} {beside} free={freeFor} onclose={() => (todo = null)} />
{/each}
{#each cal.birthday ? [cal.birthday] : [] as b (b)}<BirthdayCard {cal} {...b} />{/each}

<style>
  /* Day, week and month fill the window. A day never scrolls: its hours share what is left. A low month scrolls inside. */
  .calpage { display: flex; flex-direction: column; position: relative; }
  /* Both take most of the page's bottom padding too: every pixel makes a week or an hour taller. */
  .calpage.fill { height: calc(100vh - var(--top) - 12px); min-height: 520px; margin-bottom: -32px; }
  .calpage.hours { height: calc(100vh - var(--top) - 12px); margin-bottom: -32px; }
  .hours .timewrap { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .hours .timecard { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .calpage :global([data-running]) { overflow-x: clip; }

  .page-head { gap: 10px 12px; margin-bottom: 10px; }
  .page-title { flex: 1 1 0; min-width: max-content; font-size: 34px; font-variant-numeric: tabular-nums; }
  /* The title is the way to any day: a calendar opens under it. Its field lies over the words, unseen. */
  .goes { position: relative; flex: 0 1 auto; padding-right: 26px; border-radius: 10px; }
  .down { position: absolute; right: 2px; top: 50%; width: 18px; margin-top: -8px; fill: none; stroke: var(--ink-soft); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .jump { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: pointer; }
  :global(html[data-tab]) .goes:has(> input:focus-visible) { outline: 2px solid var(--focus); outline-offset: 2px; }
  .tools { flex: 1 1 0; display: flex; align-items: center; justify-content: flex-end; gap: 6px; }
  button { border-radius: 10px; min-height: 28px; transition: transform 160ms var(--ease-out), background-color 150ms var(--ease-out), opacity 150ms var(--ease-out); }
  button:active { transform: scale(0.97); }

  .arrow {
    width: 34px; height: 34px; border-radius: 50%;
    display: grid; place-items: center;
    background: var(--hover); color: var(--ink-soft);
  }
  .arrow svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .pill {
    min-height: 34px; padding: 0 16px; border-radius: 999px;
    background: var(--glass); border: 1px solid var(--card-line);
    font-size: 13px; font-weight: 600;
  }
  .new {
    display: inline-flex; align-items: center; gap: 6px;
    min-height: 34px; padding: 0 16px; margin-left: 8px; border-radius: 999px;
    background: var(--accent); color: var(--accent-ink);
    font-size: 13px; font-weight: 600;
  }
  .new:disabled { opacity: 0.45; }
  .new svg { width: 10px; height: 10px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  /* Beside the sidebar in the smallest window: still one line, for every day and month there is. */
  @container (max-width: 900px) and (min-width: 700px) {
    .page-title { font-size: 26px; }
    .tools { gap: 4px; }
    .pill, .new { padding: 0 13px; }
    .new { margin-left: 2px; }
  }
  @media (hover: hover) and (pointer: fine) {
    .arrow:hover { color: var(--ink); }
    .pill:hover { background: var(--soft); }
  }

  /* Quiet words under the page: the calendars, and how to get around. */
  .foot { display: flex; align-items: center; gap: 4px 14px; min-height: 34px; padding: 4px 4px 0; font-size: 12.5px; color: var(--ink-soft); }
  .chip { flex: none; padding: 0 10px; border-radius: 999px; font-size: 12px; font-weight: 600; color: var(--gold); background: var(--hover); }
  .keys-at { position: relative; flex: none; margin-left: auto; }
  .keys { padding: 0 12px; border-radius: 999px; font-size: 12.5px; font-weight: 600; color: var(--ink-soft); background: var(--hover); }
  .sheet {
    position: absolute; right: 0; bottom: calc(100% + 8px); z-index: 10; transform-origin: bottom right;
    display: grid; grid-template-columns: auto 1fr auto 1fr; gap: 8px 16px; align-items: baseline;
    width: 720px; padding: 14px 16px; border-radius: 14px;
    font-size: 12px; color: var(--ink-soft);
  }
  @container (max-width: 800px) { .sheet { grid-template-columns: auto 1fr; width: 390px; } } /* two rows of keys side by side are half as high, so they fit under a short list */
  .foot.under { margin-top: 20px; } /* under a page as long as its list: a group of its own */
  .under .sheet { top: calc(100% + 8px); bottom: auto; transform-origin: top right; } /* over the empty page, not over the list */
  .k { font-weight: 600; color: var(--ink); white-space: pre; font-variant-numeric: tabular-nums; }

  .body { position: relative; }
  .fill .body { flex: 1; min-height: 0; }
  .timecard { padding: 14px 0 4px 12px; contain: layout paint; } /* a quiet period runs to the edge of the card */
  .nocal { flex: none; margin: 0 0 14px; color: var(--ink-soft); }
  .nocal a { color: var(--accent); }
  .gatecard { flex: none; margin-bottom: 14px; padding: 16px 20px; --edge: 20px; }
  .twice { max-height: 30vh; overflow-y: auto; font-size: 13.5px; line-height: 1.45; color: var(--ink-soft); }
  .twice p { margin: 0; }
  .twice p + p { margin-top: 4px; }

  /* Day view: hours left, cards right. The cards never make the row taller than the hours: they scroll inside it. */
  .hours .timewrap.beside { display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr) minmax(260px, 320px); gap: 16px; }
  .side { contain: size; overflow-y: auto; margin: 0 -10px; padding: 0 10px 14px; } /* room for the cards' shadows inside the scroll box */
  .cards { display: flex; flex-direction: column; gap: 10px; }
  .cards > :global(*) { flex: none; }
  @media (max-width: 900px) {
    .hours .timewrap.beside { grid-template-columns: minmax(0, 1fr); grid-template-rows: auto 1fr; }
    .side { order: -1; contain: none; margin: 0; padding: 0; }
  }

  /* The empty card that one view grows out of another with (turn.ts). */
  .calpage :global(.turncard i) { position: absolute; transform-origin: 0 0; border-radius: 20px; }
  .calpage :global(.turncard .shade) { box-shadow: var(--shadow); }
  .calpage :global(.turncard .edge) { background: var(--card-line); }
  .calpage :global(.turncard .face) { background: var(--glass-solid); }

  @media (max-width: 720px) {
    /* The title and the tools: one row each. The calendar colours and the keys are laptop things. */
    .page-head { gap: 10px; margin-bottom: 10px; }
    .page-title { flex: 1 1 100%; min-width: 0; white-space: normal; font-size: 26px; }
    .tools { flex: 1 1 100%; justify-content: flex-start; }
    .tools.lone { display: none; } /* each card adds its own, and + in the bar adds an event */
    .foot > :global(.legend), .keys-at { display: none; }
    .foot { min-height: 0; }
    .foot:not(:has(.chip)) { display: none; }
    .chip { min-height: 44px; }
    .nocal a { display: inline-block; line-height: 44px; }
    .arrow { width: 44px; height: 44px; }
    .pill, .new { min-height: 44px; }
    .new { margin-left: auto; }
    /* The hours keep a height a finger can use, and the page scrolls. The day's cards stand above them. */
    .calpage.hours { height: auto; margin-bottom: 0; }
    .timecard { padding: 10px 6px 4px; --card-top: 10px; contain: none; }
    .timecard :global(.scroll) { min-height: 1008px; } /* an hour of 42 */
    .hours .timewrap.beside { display: flex; flex-direction: column; gap: 10px; }
  }

  .note {
    pointer-events: none; /* it can lie over a line of Details */
    text-shadow: none; /* the glow of words on the wallpaper is for a light ground */
    position: absolute; left: 50%; bottom: 44px; z-index: 8;
    transform: translateX(-50%);
    margin: 0; padding: 8px 14px;
    border-radius: 10px;
    background: var(--ink); color: var(--bg);
    font-size: 12px;
    box-shadow: var(--shadow);
  }
</style>
