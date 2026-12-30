<!-- Create or edit one event: title (with quick add for new ones), date, times, all day, its calendar, how often it comes, note.
     Where it is: one of the places of Life > Map, kept by the name of the event, so its own words about a place stay with it. Enter saves, Esc cancels. -->
<script module lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { keeper } from "./kept";
  import type { Every, Gone } from "./repeat";
  import type { CalendarStore, Ev } from "./store.svelte";
  export type Draft = {
    id: string | null; // null: a new event
    calendar_id: string;
    title: string;
    named?: string; // a new event of this calendar has this name when none is typed, like "Work". With it, also "", the calendar was chosen already
    date: Date; // local midnight of the start day
    s: number; // wall-clock minutes on `date`; `e` may pass 1440 when it ends after midnight
    e: number;
    allDay: boolean;
    days: number; // length of an all-day event
    location: string;
    note?: string;
    repeat?: Every; // it starts to repeat
    until?: string; // to this day, "" for no end
    series?: string; // the event that this day is a part of
    ends?: string; // a new last day for all of them; missing: it stays
    later?: boolean; // of a repeat: what is changed counts for this day and all after it
    from?: Ev; // the event as the card opened it
  };
  export type Cal = { id: string; name: string; color: string; primary: boolean; writable: boolean; /** another person owns it at Google */ shared?: boolean };

  // A click outside closes the card and saves it, and so does each other way out: only Cancel and Esc throw words away. What cannot be
  // saved yet waits here, and a line says so: a new event's words for the next new one, an old event's changes for that event.
  const card = keeper<Partial<Draft>>();

  // Two cards are never read at once: when another event was open, its card goes first, and the new one waits for it.
  const LEAVE = 56;
  let newest: object | undefined;
</script>

<script lang="ts">
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import { addDays, atMinutes, daysBetween, midnight, duration, daysFor, quickParse, toHHMM, changes } from "../calendar-time";
  import TimeField from "./TimeField.svelte";
  import Pauses from "./Pauses.svelte";
  import WhichDays from "./WhichDays.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { home } from "./home.svelte";
  import { thereWords } from "./there";
  import { EVERY, lastDay, ruleWords } from "./repeat";
  import { tagFor } from "./kinds";
  import { plain } from "./note";
  import Glide from "$lib/ui/Glide.svelte";
  import Select from "$lib/ui/Select.svelte";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import { cardDay } from "$lib/ui/date";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { iso } from "$lib/today";
  import { phone } from "$lib/phone";
  import { portal } from "$lib/media/portal";
  import { pop } from "$lib/ui/pop";
  import { onBack } from "$lib/ui/back";
  import { hold } from "$lib/mind/autosave";
  import { undo } from "$lib/undo.svelte";
  import { onPhone as far } from "$lib/phone";
  import { pageOn } from "$lib/overview/overview";
  import { places, stopsOf, type Stop } from "$lib/life/places.svelte";
  import { leaveWords, wayWords } from "$lib/life/places-logic";

  let {
    draft = $bindable(),
    calendars,
    readOnly = false,
    top,
    above = false,
    by,
    height = $bindable(0),
    cal,
    onsave,
    ondelete,
    oncancel,
  }: {
    draft: Draft;
    calendars: Cal[];
    readOnly?: boolean;
    top: number;
    above?: boolean;
    /** The event on the page: the card grows out of its side of it, and goes back there. */
    by?: () => Element | null | undefined;
    height?: number;
    /** How an event repeats, and when it rests. Only the event itself knows, its days do not. */
    cal: Pick<CalendarStore, "rule" | "pauses" | "leftOut" | "daysOf" | "back"> & Partial<Pick<CalendarStore, "every">>;
    /** False: it was not saved. `gone`: the card went by itself, and `draft` can be another event by now. */
    onsave: (d: Draft, gone?: boolean) => Promise<boolean>;
    ondelete: (how: Gone) => void;
    oncancel: () => void;
  } = $props();

  let titleInput = $state<HTMLInputElement>();
  let form = $state<HTMLFormElement>();
  const me = {}, second = !!newest;
  newest = me;
  onDestroy(() => { if (newest === me) newest = undefined; });
  const from = document.activeElement as HTMLElement | null; // the event has the keyboard again when its card goes
  onDestroy(() => queueMicrotask(() => { if (!newest && (!document.activeElement || document.activeElement === document.body) && from?.isConnected) from.focus({ preventScroll: true }); }));
  /** The shared `pop`, one card at a time. */
  const turn = (node: Element) => (way: { direction?: "in" | "out" | "both" } = {}) =>
    ({ ...pop(node)(way), ...(way.direction === "out" ? newest !== me && { duration: LEAVE } : second && { delay: LEAVE }) });
  let origin = $state(""); // it follows `top`, that changes once the height is known
  $effect(() => {
    const e = by?.(), box = form?.offsetParent?.getBoundingClientRect();
    if (!e?.isConnected || !form || !box) return;
    const r = e.getBoundingClientRect(), within = (v: number, max: number) => Math.round(Math.max(0, Math.min(v, max)));
    origin = `${within(r.left + r.width / 2 - box.left - form.offsetLeft, form.offsetWidth)}px ${within(r.top + r.height / 2 - box.top - (phone.current ? form.offsetTop : top), height)}px`;
  });
  let confirm = $state(false);
  let which = $state<"" | "ask" | "stretch" | "change">(""); // a repeat: Delete and Save ask which days, in the place of the rows
  const ask = async (w: typeof which) => { which = w; await tick(); if (!phone.current) form?.scrollIntoView({ block: "nearest", behavior: "smooth" }); };
  let badStart = $state(false);
  let badEnd = $state(false);
  // Quick add works from the times the user picked on the grid; typing "8pm" overrides them, deleting it brings them back.
  const base = { date: draft.date, s: draft.s, e: draft.e, allDay: draft.allDay };
  let quick = $state<ReturnType<typeof quickParse> | null>(null);
  // Pieces that were read and taken back: they are only words. What the name of an old event says already, such as "Monday run", never moves it.
  const words = (q: ReturnType<typeof quickParse>, of: string) => q.marks.map((m) => of.slice(m.a, m.b).toLowerCase());
  const named0 = draft.id ? words(quickParse(draft.title, new Date()), draft.title) : [];
  let off = $state.raw<string[]>(named0);
  const seen = $state({ day: "", time: "" }); // the pieces that count already: what he picks by hand after them stays

  const kept = card(draft.id);
  onDestroy(() => { if (shown && kept.get()) leave(true); kept.close(); });
  const was = { ...draft };
  const back = kept.get();
  if (back) {
    Object.assign(draft, back);
    if (!draft.id) typed(); // in a new event a typed time counts again
    else { // an old one kept its new day and time too, also one picked by hand
      const { date, s, e, allDay } = draft;
      typed();
      Object.assign(draft, { date, s, e, allDay });
    }
    noEarlyEnd();
  }
  const drop = () => kept.set();
  $effect(() => {
    if (!draft || readOnly) return; // it closes
    const now = draft.id ? changes(was, draft) : changes({ title: "", note: "", repeat: "", until: "" }, { title: draft.title, note: draft.note ?? "", repeat: draft.repeat ?? "", until: draft.until ?? "" }) as Partial<Draft>;
    kept.set(Object.keys(now).some((k) => k !== "later") ? now : undefined); // which days it counts for is no change by itself
    shown = { d: { ...$state.snapshot(draft), title }, no: series() ? "Open it and say which days it counts for." : ok ? "" : title ? "Its times are not right yet." : "It has no name yet." };
    if (kept.get()) return hold(async () => !kept.get() || leave(false)); // the window closes
  });
  /** The card as it was last, as `draft` is gone or another one when the card goes. `no`: why it cannot be saved as it stands. */
  let shown: { d: Draft; no: string } | undefined;
  async function leave(gone: boolean): Promise<boolean> {
    const { d, no } = shown!;
    if (!no) return keep(d, gone);
    undo.problem = `${d.title ? `“${d.title}”` : "The event"} is not saved. ${no}`;
    return false;
  }

  onMount(() => {
    // On a phone an old event opens to be read: no keyboard over it.
    if (phone.current && draft.id) return;
    const from = document.activeElement as HTMLElement | null;
    titleInput?.focus({ preventScroll: true });
    // The card can be taller than the window: bring the whole popover into view.
    if (!phone.current) form?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    return () => { const at = document.activeElement; if (from?.isConnected && (!at || at === document.body || form?.contains(at))) from.focus({ preventScroll: true }); };
  });
  $effect(() => onBack(() => oncancel())); // Android's Back closes it before it leaves the page
  // On a phone it is a sheet over the whole window, so it leaves its card. At the top: the keyboard comes from below.
  const onPhone = (node: HTMLElement) => (phone.current ? portal(node) : undefined);

  function typed() {
    if (!draft.title.trim()) off = named0;
    const q = quickParse(draft.title, new Date(), off);
    quick = q.s !== null || q.date ? q : null;
    const said = (day: boolean) => q.marks.filter((m) => (m.kind === "day") === day).map((m) => draft.title.slice(m.a, m.b).toLowerCase()).join(" ");
    const day = said(true), time = said(false);
    if (day !== seen.day) { seen.day = day; draft.date = q.date ?? base.date; noEarlyEnd(); }
    if (time === seen.time) return;
    seen.time = time;
    draft.s = q.s ?? base.s;
    draft.e = q.e ?? (q.s !== null ? q.s + base.e - base.s : base.e);
    draft.allDay = q.s === null && base.allDay;
  }
  /** Keeps the day or the time in the title as a word. */
  function asWord(day: boolean) {
    off = [...off, ...quick!.marks.filter((m) => (m.kind === "day") === day).map((m) => draft.title.slice(m.a, m.b).toLowerCase())];
    typed();
    titleInput?.focus();
  }
  /** A repeat cannot end before its first day. */
  function noEarlyEnd() { if (draft.until && draft.until < iso(draft.date)) draft.until = ""; }
  function allDay(on: boolean) {
    const days = daysFor(draft.s, draft.e);
    if (on) draft.days = days;
    else if (draft.days !== days) { // the last day he picked stays
      const e = (draft.e % 1440 || 1440) + (draft.days - 1) * 1440;
      draft.e = e > draft.s ? e : draft.s + 60;
    }
    draft.allDay = base.allDay = on;
  }

  function setStart(v: number) {
    Object.assign(base, { s: v, e: v + draft.e - draft.s });
    draft.e = v + draft.e - draft.s;
    draft.s = v;
  }
  function setEnd(v: number) {
    base.e = v;
    draft.e = v;
  }

  // ---- The day ----

  const dayText = (v: string) => (v ? cardDay(v) : "");
  function setDay(v: string) {
    // "Clear" has no meaning here: the field shows its day again.
    draft.date = v ? midnight(new Date(`${v}T00:00`)) : new Date(draft.date);
    base.date = draft.date;
    noEarlyEnd();
  }
  const last = $derived(iso(addDays(draft.date, draft.days - 1)));
  const setLast = (v: string) => (v ? (draft.days = Math.max(1, daysBetween(draft.date, new Date(`${v}T00:00`)) + 1)) : (draft.date = new Date(draft.date)));

  // ---- How often ----

  let says = $state<string | null>(null); // the rule of an event that repeats, null until it is read
  untrack(() => { if (draft.series) cal.rule(draft).then((r) => (says = r)); });
  const oldEnd = $derived(says ? lastDay(says) : "");
  const how = $derived(says === null ? "Repeats" : ruleWords(says).replace(/ until .*/, ""));

  // ---- The note. One with marks of a web page in it, as Google wrote them, is shown as words. Typing in it keeps the words. ----

  const marked = $derived(plain(was.note ?? ""));
  const grow = (el: HTMLTextAreaElement, _text: unknown) => {
    const fit = () => { el.style.height = "auto"; el.style.height = `${Math.min(el.scrollHeight, 132)}px`; };
    tick().then(fit); // its words come in after it stands
    return { update: fit };
  };

  function arrows(e: KeyboardEvent) {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (!step || readOnly) return;
    e.preventDefault();
    const n = (choices.findIndex((c) => c.id === draft.calendar_id) + step + choices.length) % choices.length;
    picked = true;
    draft.calendar_id = choices[n].id;
    (e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>("[role=radio]")[n].focus();
  }

  // Every event has a tag: its calendar. A new one gets the likely tag while its name is typed, until he picks one himself.
  let picked = $state(!!draft.id || draft.named !== undefined || !!back?.calendar_id);
  const first = draft.calendar_id;
  $effect(() => {
    if (picked || !draft || readOnly) return;
    const to = tagFor(title, untrack(() => calendars.filter((c) => c.writable)), untrack(() => cal.every ?? [])) || first;
    untrack(() => { if (draft.calendar_id !== to) draft.calendar_id = to; });
  });

  // Writable calendars to pick from; a read-only event shows only its own.
  const choices = $derived(readOnly ? calendars.filter((c) => c.id === draft.calendar_id) : calendars.filter((c) => c.writable));
  const named = $derived(!draft.id && draft.calendar_id === was.calendar_id ? draft.named ?? "" : "");
  const title = $derived((quick ? quick.title : draft.title).trim() || named || draft.title.trim());
  const ok = $derived(!!title && (draft.allDay || ((draft.e > draft.s || (!!draft.id && draft.s === was.s && draft.e === was.e)) && !badStart && !badEnd)) && !readOnly);
  // An end on another day names it: "Thu" the next morning, "Sat 26 Dec" after days.
  const endDay = $derived(draft.e > 1440 ? fmtDate(addDays(draft.date, Math.floor(draft.e / 1440)), draft.e - draft.s >= 1440 ? { weekday: "short", day: "numeric", month: "short" } : { weekday: "short" }) + " · " : "");

  // Its own clock, when that is not this laptop's.
  const there = $derived(thereWords(draft.from?.zone, atMinutes(draft.date, draft.s), atMinutes(draft.date, draft.e)));

  // ---- Where it is. An event that exists takes it at once, as the count on Overview does, a new one when it is saved. ----

  const mapped = !far() && pageOn("/map");
  let stop = $state.raw<Stop>();
  let spot = $state<string>(); // picked for a new event
  const whereNow = async () => { const day = midnight(was.date); stop = (await stopsOf(day, addDays(day, 1))).find((s) => s.id === was.id && s.start === was.from?.start); };
  onMount(() => { if (mapped) places.load().then((all) => (all.length && was.id && !was.allDay ? whereNow() : undefined)).catch(() => {}); });
  const byName = $derived(places.list.find((p) => p.events.some((e) => e.toLowerCase() === title.toLowerCase()))?.name ?? "");
  const place = $derived(spot ?? (stop?.at || byName));
  async function settle(at: string) {
    if (!draft.id) return void (spot = at);
    try { await places.event(was.title, at); await whereNow(); } catch (e) { undo.problem = String(e); }
  }

  // The Overview ticket counts to this event. Not offered for a day of a repeat: one that counts already can still be stopped.
  const counted = $derived(!!draft.id && prefs.countdown?.id === draft.id);
  const mark = () => ({ id: draft.id!, title: title.slice(0, 200), date: iso(draft.date), place: "" });
  const count = (on: boolean) => setPref("countdown", on ? mark() : null).catch(() => {});

  /** A change of a repeat asks which days take it. A new last day counts for all of them anyway. */
  const series = () => !!draft.series && home.own && Object.keys(changes(was, draft)).some((k) => k !== "later" && k !== "ends");
  function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!ok || !draft) return; // no draft: a second Enter while the card goes
    if (series()) return void ask("change");
    send();
  }
  function send(later?: boolean) {
    if (draft) keep({ ...draft, title, later });
  }
  async function keep(d: Draft, gone = false) {
    const words = kept.get();
    drop(); // at once: the next new event starts empty while this one is on its way
    const saved = await onsave(d, gone);
    if (!saved && words && !kept.get()) kept.set(words);
    if (saved && place && (spot !== undefined || d.title !== was.title)) places.event(d.title, place).catch((e) => (undo.problem = String(e))); // the place goes along with a new name
    return saved;
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && drop()} />

<!-- On a phone the dark ground closes it on the click, not on the press: else the click lands on the event under it. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="popwrap" use:onPhone onclick={(e) => e.target === e.currentTarget && oncancel()}>
<form
  bind:this={form}
  class="pop float"
  style:top="{top}px"
  style:transform-origin={origin || (above ? "bottom center" : "top center")}
  bind:offsetHeight={height}
  onsubmit={submit}
  transition:turn
  onoutrostart={() => setTimeout(kept.close)}
  aria-label={draft.id ? "Edit event" : "New event"}
>
  <input
    class="title"
    bind:this={titleInput}
    bind:value={draft.title}
    oninput={typed}
    placeholder={draft.id ? "Title" : named || "Add a title"}
    aria-label="Title"
    maxlength="200"
    autocomplete="off"
    disabled={readOnly}
  />
  {#if !draft.id || quick}
    <!-- Always there for a new event, so typing never moves the rows below. -->
    <p class="hint new" aria-live="polite">
      {#if quick}<strong>{quick.title || named || "Untitled"}</strong> 
        {#each [true, false] as day (day)}{#if day ? quick.date : quick.s !== null}{@const says = day ? seen.day : seen.time}
          <button type="button" class="read" aria-label="{says}. Press to keep it as a word" onclick={() => asWord(day)}>{says}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg></button>{/if}{/each}
      {:else}You can type a time too: “Gym 18:00-19:30”{/if}
    </p>
  {:else if back && !readOnly}
    <p class="hint">Your changes from before, not saved yet.</p>
  {/if}

  {#if which}
    <WhichDays day={iso(midnight(new Date(draft.from!.start.length === 10 ? `${draft.from!.start}T00:00` : draft.from!.start)))} stretch={which === "stretch"} change={which === "change"} own={home.own}
      days={async (from, to) => (await cal.daysOf(draft.from!, from, to)).map((e) => iso(new Date(e.all_day ? `${e.start}T00:00` : e.start)))}
      onpick={(how) => { if (which === "change") return send(how === "later" || undefined); drop(); ondelete(how); }} onback={() => (which = "")} />
  {:else}
  <div class="row when">
    <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="6" /><path d="M8 4.8V8l2.2 1.4" /></svg>
    <input data-date class="chip" use:dateField={[iso(draft.date), setDay, "", dayText]} aria-label={draft.allDay && draft.days > 1 ? "First day" : "Day"} disabled={readOnly} />
    {#if draft.allDay}
      <span class="dash">to</span>
      <input data-date class="chip" use:dateField={[last, setLast, iso(draft.date), dayText]} aria-label="Last day" disabled={readOnly} />
    {/if}
    <label class="whole"><Switch small on={draft.allDay} label="All day" disabled={readOnly} onchange={allDay} />All day</label>
  </div>
  {#if !draft.allDay}
    <div class="row times">
      <TimeField value={draft.s} label="Starts" bind:invalid={badStart} onchange={setStart} disabled={readOnly} />
      <span class="dash">–</span>
      <TimeField value={draft.e} after={draft.s} label="Ends" bind:invalid={badEnd} onchange={setEnd} disabled={readOnly} />
      <span class="len">{draft.e > draft.s ? endDay + duration(draft.e - draft.s) : ""}</span>
    </div>
    {#if badStart || badEnd}<p class="hint" role="alert">That is not a time. Try 18:30 or 6pm.</p>{:else if there}<p class="hint in">{there}</p>{/if}
  {/if}

  {#if choices.length}
    <div class="row where"><span class="lab">Tag</span>
    <!-- The radios take focus, not the group. -->
    <!-- svelte-ignore a11y_interactive_supports_focus -->
    <div class="cals" role="radiogroup" aria-label="Tag" onkeydown={arrows} style:--cal={choices.find((c) => c.id === draft.calendar_id)?.color}>
      <Glide />
      {#each choices as c (c.id)}
        <button
          type="button"
          class="glide-chip"
          role="radio"
          aria-checked={draft.calendar_id === c.id}
          tabindex={draft.calendar_id === c.id ? 0 : -1}
          style:--cal={c.color}
          disabled={readOnly}
          onclick={() => { picked = true; draft.calendar_id = c.id; }}
        >
          <i></i>{c.name}
        </button>
      {/each}
    </div>
    </div>
  {/if}

  {#if draft.series || !readOnly}
    <div class="row often">
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 7.5A5 5 0 0 1 12.2 5M13 8.5A5 5 0 0 1 3.8 11M12.4 2.4V5.2H9.6M3.6 13.6v-2.8h2.8" /></svg>
      {#if draft.series}
        <span class="how">{how}</span>
        {#if says}
          <span class="dash">until</span>
          <input data-date class="chip" use:dateField={[draft.ends ?? oldEnd, (v) => (draft.ends = v === oldEnd ? undefined : v), iso(was.date), dayText]} placeholder={/COUNT=/i.test(says) ? "a day" : "No end"} aria-label="Last day of the repeat" disabled={readOnly} />
        {/if}
      {:else}
        <Select class="sm" options={EVERY} bind:value={() => draft.repeat ?? "", (v) => (draft.repeat = v as Every)} label="How often" />
        {#if draft.repeat}
          <span class="dash">until</span>
          <input data-date class="chip" use:dateField={[draft.until ?? "", (v) => (draft.until = v), iso(draft.date), dayText]} placeholder="No end" aria-label="Last day of the repeat" />
        {/if}
      {/if}
    </div>
    {#if draft.repeat === "month" && draft.date.getDate() > 28}<p class="hint in">A month without a {draft.date.getDate()}{draft.date.getDate() === 31 ? "st" : "th"} is left out.</p>{/if}
    {#if draft.series && (home.own || !readOnly)}<Pauses list={() => cal.pauses(untrack(() => draft))} one={() => cal.leftOut(untrack(() => draft))} back={(from, to, id) => { cal.back(draft, from, to, id); drop(); oncancel(); }} more={() => ask("stretch")} {readOnly} />{/if}
  {/if}

  {#if mapped && places.list.length && !draft.allDay}
    <div class="row often at">
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 14.2C4.9 11.1 3.4 8.8 3.4 6.5a4.6 4.6 0 0 1 9.2 0c0 2.3-1.5 4.6-4.6 7.7z" /><circle cx="8" cy="6.5" r="1.5" /></svg>
      <Select class="sm" label="Where it is" options={[{ value: "", label: "No place" }, ...places.list.map((p) => ({ value: p.name, label: p.name }))]} value={place} onchange={settle} />
      {#if stop?.way && place === stop.at}<span class="len">{leaveWords(stop.way, new Date())}, {wayWords(stop.way)}</span>{/if}
    </div>
  {/if}

  {#if !readOnly || was.note}
    <div class="row">
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.5 4.5h11M2.5 8h11M2.5 11.5h7" /></svg>
      <textarea class="note" data-prose rows="1" use:grow={draft.note} bind:value={() => (marked !== null && draft.note === was.note ? marked : draft.note ?? ""), (v) => (draft.note = v)} placeholder="Note" aria-label="Note" maxlength="4000" readonly={readOnly}></textarea>
    </div>
  {/if}

  {#if draft.series && !readOnly && draft.ends !== undefined}<p class="hint in">The new last day counts for every day of it.</p>
  {:else if draft.series && !readOnly && !home.own}<p class="hint in">Other changes are for this day only.</p>{/if}

  {#if draft.id && title && (counted || (!draft.series && iso(draft.date) >= iso(new Date())))}
    <label class="row whole down"><Switch small on={counted} label="Count down to it on Overview" onchange={count} />Count down to it on Overview</label>
  {/if}

  <div class="foot">
    {#if readOnly}
      <span class="ro">This calendar is read only.</span>
    {:else if draft.id}
      <button type="button" class="del" class:sure={confirm} onclick={() => (draft.series ? ask("ask") : confirm ? (drop(), ondelete("one")) : (confirm = true))}>
        {confirm ? "Delete?" : "Delete"}
      </button>
    {/if}
    <span class="gap"></span>
    <button type="button" class="ghost" onclick={() => (drop(), oncancel())}>{readOnly ? "Close" : "Cancel"}</button>
    {#if !readOnly}
      <button type="submit" class="save" disabled={!ok}>{draft.id ? "Save" : "Add"}</button>
    {/if}
  </div>
  {/if}
</form>
</div>

<style>
  .pop {
    position: absolute; left: 12px; right: 12px; z-index: 6;
    display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; /* a long title field must not widen the card */
    padding: 14px;
    border-radius: 18px;
  }

  .popwrap { display: contents; }

  input, textarea { border: 0; background: none; outline-offset: 2px; }
  input:disabled { opacity: 1; }
  .title {
    min-height: 40px; padding: 0 12px;
    border-radius: 10px;
    background: var(--field);
    font-size: 17px; font-weight: 500;
  }
  .title::placeholder, .note::placeholder { color: var(--ink-faint); font-weight: 400; }
  .hint { margin: -4px 2px 0; font-size: 12px; color: var(--ink-soft); }
  .hint strong { color: var(--ink); font-weight: 600; }

  .hint.new { display: flex; align-items: center; gap: 6px; min-height: 35px; margin-block: -4px; } /* as tall with its first words as with what was read */
  .hint strong { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .read { flex: none; display: inline-flex; align-items: center; gap: 4px; min-height: 22px; padding: 0 6px 0 9px; background: color-mix(in oklab, var(--gold) 26%, transparent); color: var(--ink); font-size: 12px; font-weight: 600; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .read svg { width: 10px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; opacity: 0.6; }

  .row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; min-height: 32px; }
  .row > svg { flex: none; width: 16px; height: 16px; margin: 0 2px 0 4px; fill: none; stroke: var(--ink-faint); stroke-width: 1.4; stroke-linecap: round; stroke-linejoin: round; }
  .when { margin-bottom: -4px; }
  .times { padding-left: 30px; }
  .chip { width: auto; field-sizing: content; min-width: 6ch; min-height: 32px; padding: 0 12px; border-radius: 10px; background: var(--field); font-size: 14px; font-weight: 500; }
  .chip:hover:not(:disabled) { background: var(--hover); }
  .chip::placeholder { font-weight: 400; }
  .chip:disabled { cursor: default; }
  .often { --sel-bg: var(--field); padding-left: 30px; } /* a long rule takes a second line, under its words */
  .often > svg { margin-left: -26px; }
  .often :global(.sel) { min-height: 32px; border-radius: 10px; font-size: 14px; font-weight: 500; color: var(--ink); }
  .how { font-size: 14px; font-weight: 500; }
  .hint.in { margin: -4px 0 0 30px; }
  .note { flex: 1; min-width: 0; min-height: 32px; align-self: stretch; padding: 6px 4px; border-radius: 10px; font-size: 14px; line-height: 20px; resize: none; color: inherit; font-family: inherit; }
  .dash { color: var(--ink-faint); }
  .len { font-size: 12px; color: var(--ink-faint); font-variant-numeric: tabular-nums; min-width: 40px; }

  button { min-height: 28px; border-radius: 999px; transition: transform 160ms var(--ease), background-color 150ms var(--ease), opacity 150ms var(--ease); }
  button:active:not(:disabled) { transform: scale(0.97); }
  button:disabled { cursor: default; }

  .whole {
    margin-left: auto;
    display: inline-flex; align-items: center; gap: 8px;
    min-height: 28px; padding: 0 6px;
    font-size: 12px; font-weight: 500; color: var(--ink-soft);
  }

  .down { justify-self: start; margin: 0; padding: 0 4px; }
  .where { flex-wrap: nowrap; align-items: baseline; }
  .lab { flex: none; padding-left: 4px; font-size: 12px; font-weight: 500; color: var(--ink-soft); }
  .cals {
    flex: 1; min-width: 0; display: flex; flex-wrap: wrap; gap: 6px; --rest: var(--field);
    --glide: color-mix(in oklab, var(--cal) 22%, var(--card));
    --glide-shadow: inset 0 0 0 1.5px color-mix(in oklab, var(--cal) 70%, var(--card));
  }
  .cals button {
    display: inline-flex; align-items: center; gap: 6px;
    padding: 0 12px 0 10px; min-height: 30px;
    font-size: 12px; font-weight: 500; color: var(--ink-soft);
  }
  .cals button:hover:not(:disabled) { color: var(--ink); }
  .cals i { width: 8px; height: 8px; border-radius: 50%; background: var(--cal); }
  .cals button[aria-checked="true"] { color: var(--ink); font-weight: 600; }

  .foot { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 6px 4px; margin-top: 2px; }
  .gap { flex: 1; }
  .ro { font-size: 12px; color: var(--ink-faint); }
  .ghost, .save, .del { padding: 0 10px; min-height: 32px; font-size: 12px; font-weight: 600; }
  .ghost { background: var(--hover); color: var(--ink-soft); }
  .ghost:hover { color: var(--ink); }
  .save { background: var(--accent); color: var(--accent-ink); }
  .save:disabled { opacity: 0.45; }
  .del { padding: 0 10px; color: var(--ink-soft); }
  .del:hover { color: var(--accent); background: var(--hover); }
  .del.sure { background: var(--accent-deep); color: var(--accent-ink); }

  @media (max-width: 720px) {
    .popwrap { display: block; position: fixed; inset: 0; z-index: 40; background: var(--scrim); }
    .pop { left: 10px; right: 10px; top: calc(env(safe-area-inset-top, 0px) + 10px) !important; max-height: calc(100dvh - 20px); overflow-y: auto; }
    .title, .note, .chip { font-size: 16px; min-height: 44px; }
    .note { padding: 12px 4px; }
    .often :global(.sel) { min-height: 44px; } /* under 16px some phones zoom in */
    .whole, .cals button, .ghost, .save, .del { min-height: 44px; }
    .save { flex: 1 0 auto; } /* on the narrowest phone it takes a row of its own */
    .times :global(input) { min-height: 44px; font-size: 16px; }
  }
</style>
