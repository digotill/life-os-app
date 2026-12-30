<!-- What the calendar is made of, as one list by date: what is on now, then what comes next, up to a year ahead. A button for each kind, and for
     each calendar that is no kind of its own, leaves only its lines, and gives its colour, its switch and a way to add to it. Periods, work,
     lessons, events and birthdays change right here; travel and tasks open their page. A calendar gets its name here too, and a new one stands
     at the end of the buttons. Until the events are copied out of Google, the card with the button for it is on top (Gate.svelte). -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { goto } from "$app/navigation";
  import { tidy } from "$lib/shell/new.svelte";
  import { page } from "$app/state";
  import { tick, untrack } from "svelte";
  import { AREAS } from "$lib/nav";
  import { isOff } from "$lib/prefs-logic";
  import { onPhone } from "$lib/phone";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { afterSwap } from "$lib/motion";
  import { takeFocus } from "$lib/run";
  import { Sure } from "$lib/sure.svelte";
  import { offerBack } from "$lib/undo.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { atOnce } from "$lib/ui/glides";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { fmtDate } from "$lib/fmt";
  import { addDays, atMinutes, mark, midnight, minutesInDay, nextFree, parseTime, timedOn, ymd } from "../calendar-time";
  import type { Beside } from "./beside.svelte";
  import { freeColor } from "./colors";
  import EventPopover, { type Cal, type Draft } from "./EventPopover.svelte";
  import Gate from "./Gate.svelte";
  import { cardOn, home } from "./home.svelte";
  import { calsOf, colorId, kindName, dueWords, inOrder, linesOf, lineWords, months, type Kind, type Words } from "./kinds";
  import Periods from "./Periods.svelte";
  import type { Quiet } from "./quiet";
  import { newDraft, toDraft, type CalendarStore, type Ev } from "./store.svelte";
  import { thereAt } from "./there";
  import Swatches from "./Swatches.svelte";
  import "./bar.css";

  let { cal, beside, clock, gate, draft = $bindable(null), onday }: {
    cal: CalendarStore; beside: Beside; clock: Date; gate: boolean; draft?: Draft | null; onday: (d: Date) => void;
  } = $props();

  const today = $derived(ymd(clock));
  /** `long`: a stretch of days, with its name in italics as in the other views. */
  type Row = Words & { key: string; name: string; from: Date; now: boolean; tone: string; long?: boolean; go: (el: HTMLElement) => void };
  type Part = {
    id: string; name: string;
    /** The dot: a calendar's own colour, or the one of the kind. */
    dot: { id: string; name: string; color: string };
    /** null: it always shows. */
    on: boolean | null; turn: (on: boolean) => void;
    /** The calendars it is made of, to give them a name. */
    cals?: Cal[];
    rows: Row[]; none: string; add: [label: string, go: (el: HTMLElement) => void]; page?: [href: string, label: string];
  };

  // ---- On and off, and the colour ----

  const setKind = (k: Kind, on: boolean) => save("kindsOff", on ? prefs.kindsOff.filter((x) => x !== k) : [...prefs.kindsOff, k]);
  const setCals = (ids: string[], on: boolean) => save("calOff", on ? prefs.calOff.filter((x) => !ids.includes(x)) : [...new Set([...prefs.calOff, ...ids])]);
  const save = <K extends "kindsOff" | "calOff">(k: K, v: string[]) => void setPref(k, v).catch((e) => cal.say(String(e)));
  const dot = (k: Kind, name: string, color: string) => ({ id: colorId(k), name, color: prefs.calColors[colorId(k)] ?? color });

  // ---- The kinds and their lines ----

  const events = $derived.by(() => {
    const by = Map.groupBy(beside.every, (e) => cal.kindOf(e) ?? e.calendar_id);
    // Work that stands in the main calendar is in both lists: what was put into a calendar is always in the list of it.
    for (const k of ["work", "lessons"] as const) for (const e of by.get(k) ?? []) by.set(e.calendar_id, [...(by.get(e.calendar_id) ?? []), e]);
    return by;
  });
  const lines = (of: Ev[] | undefined): Row[] => linesOf((of ?? []).filter((e) => e.calendar_id !== "papers"), clock)
    .map((l) => ({ ...l, more: [l.more, l.ev.all_day ? "" : thereAt(l.ev.zone, l.from)].filter(Boolean).join(" · "), tone: cal.tint(l.ev), go: (el) => open(l.ev, el) }));
  const stretch = (q: Quiet<Ev>, go: Row["go"]): Row => ({ ...lineWords(q.from, q.to, true, clock), key: q.key, name: q.name, from: q.from, now: q.from <= clock, tone: q.tone, long: true, go });
  const shut = (href: string) => isOff(AREAS, prefs.hidden, href);
  const fresh = (href: string) => () => void goto(`${href}?new=${Date.now()}`);

  /** Work and lessons: a calendar with such a name, and the events of the main one that say so. `title`: the name of what is added without one.
   *  With no such calendar the first thing that is added makes it, so it stands here whatever its name is. */
  function own(k: "work" | "lessons", plain: string, title: string, hours: [number, number], add: string, none: string): Part {
    const name = kindName(k, cal.coloured, plain);
    const cals = calsOf(k, cal.coloured), all = cals.filter((c) => !c.primary).map((c) => c.id), rows = lines(events.get(k));
    const off = beside.off(k) || (!!all.length && all.length === cals.length && all.every((id) => prefs.calOff.includes(id)));
    return {
      id: k, name, rows, none, on: !off, cals,
      dot: cals.length ? { id: cals[0].id, name, color: cals[0].color } : dot(k, name, rows[0]?.tone ?? cal.newCal()?.color ?? "var(--accent)"),
      turn: (on) => { setKind(k, on); if (on && all.length) setCals(all, true); },
      add: [add, (el) => {
        const make = home.own && !cals.length ? { id: `new:${k}`, name, color: prefs.calColors[colorId(k)] ?? freeColor(cal.coloured.map((c) => c.color)), primary: false, writable: true } : null;
        create(make ?? cals.find((c) => c.writable), { named: title, title: make || cals.length ? "" : title, repeat: k === "lessons" ? "week" : "" }, el, hours, make);
      }],
    };
  }
  const parts = $derived.by((): Part[] => {
    const out: Part[] = [];
    if (!gate) {
      const all = beside.allQuiet.filter((q) => !q.trip && +q.to > +midnight(clock));
      out.push({
        id: "periods", name: "Periods", dot: dot("periods", "Periods", all[0]?.tone ?? "var(--ring-4)"), on: !beside.off("periods"), turn: (on) => setKind("periods", on),
        rows: all.map((q) => stretch(q, (el) => period(q, el))), none: "No period in the next year.", add: ["Add period", (el) => period(null, el)],
      });
    }
    if (!shut("/travel")) out.push({
      id: "travel", name: "Travel", dot: dot("travel", "Travel", "var(--ring-6)"), on: !beside.off("travel"), turn: (on) => setKind("travel", on),
      rows: beside.allQuiet.filter((q) => q.trip && q.to > clock).map((q) => stretch(q, () => void goto(`/travel?trip=${encodeURIComponent(q.trip!)}`))),
      none: "No trip in the next year.", add: ["Add trip", fresh("/travel")], page: ["/travel", "Open Travel"],
    });
    if (!gate) out.push(
      own("work", "Work", "Work", [9 * 60, 17 * 60], "Add work", "No work in the next year."),
      own("lessons", "Lessons", "Lecture", [10 * 60, 11 * 60], "Add lesson", "No lesson in the next year."),
    );
    if (!shut("/plan")) {
      const due = [...beside.allDue].flatMap(([d, all]) => all.filter((t) => !t.it.done).map((t) => ({ d, t })));
      const color = dot("tasks", "Tasks", "var(--accent)");
      out.push({
        id: "tasks", name: "Tasks", dot: color, on: !beside.off("tasks"), turn: (on) => setKind("tasks", on),
        rows: due.map(({ d, t }) => ({
          ...dueWords(d, t.time?.s ?? null, clock), key: t.key, name: t.name, from: atMinutes(parseTime(d, true), t.time?.s ?? 0), now: false, tone: color.color,
          go: () => void goto(`/plan?task=${encodeURIComponent(`${t.it.file} ${t.it.line}`)}`),
        })),
        none: "No to-do has a date.", add: ["Add to-do", fresh("/plan")], page: ["/plan", "Open To-do"],
      });
    }
    out.push({
      id: "birthdays", name: "Birthdays", dot: dot("birthdays", "Birthdays", "var(--gold)"), on: !beside.off("birthdays"), turn: (on) => setKind("birthdays", on),
      cals: cal.coloured.filter((c) => /^birthdays$/i.test(c.name)),
      rows: lines(events.get("birthdays")), none: "No birthday yet.", add: ["Add birthday", (el) => (cal.birthday = { p: null, by: el })],
    });
    const taken = new Set((["work", "lessons"] as const).flatMap((k) => calsOf(k, cal.coloured).map((c) => c.id)));
    if (!gate) for (const c of cal.coloured) if (!taken.has(c.id) && !/^birthdays$/i.test(c.name)) out.push({
      id: c.id, name: c.name, dot: c, on: c.primary ? null : !prefs.calOff.includes(c.id), turn: (on) => setCals([c.id], on), cals: [c],
      rows: lines(events.get(c.id)), none: "Nothing more in the next year.", add: ["Add event", (el) => create(c.writable ? c : undefined, { named: "" }, el)],
    });
    return out;
  });

  let list = $state<HTMLElement>();
  let only = $state(""); // the kind whose lines show, "" for all
  const one = $derived(parts.find((c) => c.id === only));
  const of = (c: Part) => c.rows.map((r) => ({ ...r, key: `${c.id} ${r.key}`, same: r.key, kind: c.name, off: c.on === false }));
  /** In All a line stands once, under the first kind that has it. */
  const once = <R extends { same: string }>(all: R[]) => { const seen = new Set<string>(); return all.filter((r) => !seen.has(r.same) && seen.add(r.same)); };
  const rows = $derived(inOrder(one ? of(one) : once(parts.flatMap(of))));
  const MANY = 40;
  let long = $state(false); // all lines, however many
  const groups = $derived(months(long || rows.length <= MANY + 1 ? rows : rows.slice(0, MANY), clock));
  /** `seen`: pressed with the mouse. The card stands still, the old lines are gone and the new ones fade in, so two lists are never read at once. */
  async function choose(id: string, seen: boolean) {
    atOnce();
    only = id === only ? "" : id;
    long = false;
    await tick();
    if (seen) for (const e of list?.children ?? []) e.animate({ opacity: [0, 1] }, { duration: 140, easing: "ease-out" });
  }
  // On a phone the buttons are one long row: the chosen one comes into the middle of it.
  $effect(() => {
    const b = only ? root?.querySelector<HTMLElement>(".kinds [aria-pressed=true]") : undefined, row = b?.parentElement;
    row?.scrollTo({ left: b!.offsetLeft - row.offsetLeft - (row.clientWidth - b!.offsetWidth) / 2, behavior: "smooth" });
  });

  // ---- The name of a calendar, and a new one ----

  const lone = (p: Part) => (home.own && p.id !== "birthdays" && p.cals?.length === 1 ? p.cals[0] : undefined); // its name is the title
  const several = (p: Part) => (!home.own || lone(p) ? [] : (p.cals ?? []));
  const about = (p: Part) => p.on === null ? (several(p).length ? "" : "Always in the calendar") : p.on ? "In the calendar" : "Not in the calendar";
  const partOf = (id: string) => parts.find((p) => p.cals?.some((c) => c.id === id))?.id ?? "";
  async function rename(c: Cal, el: HTMLInputElement) {
    const word = el.value.trim();
    if (!word || word === c.name) return void (el.value = c.name);
    const err = await cal.change(() => invoke("calendar_rename", { id: c.id, name: word }));
    if (err) cal.say(err); // the word he typed stays in the field
    else if (only && !one) only = partOf(c.id); // "Uni" that is now "Club" is no longer the kind Lessons
  }
  const sure = new Sure(); // asks twice before it goes
  /** With all its events into the bin. The bar brings it back. */
  async function drop(c: Cal) {
    let kept = "";
    const err = await cal.change(async () => { kept = await invoke<string>("calendar_remove", { id: c.id }); });
    if (err) return cal.say(err);
    if (!one) only = "";
    offerBack("Deleted", c.name, async () => { const no = await cal.change(() => invoke("bin_restore", { kept })); if (no) throw no; });
  }
  let adding = $state(false), fresher = $state(""), busy = $state(false);
  async function add(e: SubmitEvent) {
    e.preventDefault();
    const name = fresher.trim();
    if (!name || busy) return;
    busy = true;
    fresher = "";
    let id = "";
    const err = await cal.change(async () => { id = (await invoke<Cal>("calendar_add", { name, color: freeColor(cal.coloured.map((c) => c.color)) })).id; });
    busy = false;
    if (err) { fresher = name; return cal.say(err); }
    adding = false;
    if (partOf(id)) only = partOf(id);
  }

  // ---- An event is changed right here ----

  const POP = 340;
  let make = $state.raw<Cal | null>(null); // the calendar that the open card makes when it is saved
  let root = $state<HTMLElement>(), spot = $state.raw<{ by: HTMLElement; left: number; top: number }>();
  function put(d: Draft, el: HTMLElement) {
    const r = el.getBoundingClientRect(), box = root!.getBoundingClientRect();
    spot = { by: el, left: Math.max(0, Math.min(r.left - box.left, box.width - POP)), top: r.bottom - box.top + 6 };
    draft = d;
  }
  let pressed = $state.raw<{ q: Quiet<Ev> | null; by: Element } | null>(null); // the small card of a period
  function period(q: Quiet<Ev> | null, by: Element) {
    if (!q && !cal.newCal()) return cal.cantNew();
    if (!q?.events[0]?.id.startsWith("tmp-")) pressed = { q, by }; // else it is still being saved
  }
  function open(ev: Ev, el: HTMLElement) {
    if (cal.openPerson(ev, el) || ev.id.startsWith("tmp-")) return;
    make = null;
    put(toDraft(ev), el);
  }
  function create(to: { id: string } | undefined, more: Partial<Draft>, el: HTMLElement, hours?: [number, number], fresh: Cal | null = null) {
    const c = to ?? cal.newCal();
    if (!c) return cal.cantNew();
    const now = minutesInDay(clock, midnight(clock)), day = hours && hours[0] < now ? addDays(midnight(clock), 1) : midnight(clock);
    const [s, e] = hours ?? nextFree(timedOn(cal.events, day), now);
    make = fresh;
    put({ ...newDraft(c.id, day, s, e), ...more }, el);
  }
  async function keep(d: Draft, gone = false) {
    if (!gone) draft = null;
    if (make && d.calendar_id === make.id) {
      const { name, color } = make;
      let id = "";
      const err = await cal.change(async () => { id = (await invoke<Cal>("calendar_add", { name, color })).id; });
      if (err) { cal.say(err); return false; }
      d = { ...d, calendar_id: id };
    }
    const old = !!d.id, ok = await cal.save(d), where = cal.coloured.find((c) => c.id === d.calendar_id)?.name;
    if (ok) cal.say(`${old ? "Saved" : where ? `Added to ${where}` : "Added"}: ${mark(d.title).name || "No name"}, ${fmtDate(d.date, { weekday: "long", day: "numeric", month: "long" })}.`);
    return ok;
  }

  // "/calendar/details#birthdays", with "?person=Mum" for the card of one: the old addresses of People, Search, Ask and Jarvis lead here.
  let lead = $state.raw<{ who: string | null } | null>(null);
  $effect(() => {
    const who = page.url.searchParams.get("person");
    if (who === null && page.url.hash !== "#birthdays") return;
    lead = { who };
    tidy();
  });
  $effect(() => {
    if (!lead || cal.phase === "loading") return; // the lines are there then
    const { who } = lead;
    untrack(async () => {
      lead = null;
      only = "birthdays";
      const p = (await cal.readPeople().catch(() => [])).find((x) => x.name === who);
      await afterSwap(); // a new page starts at its top
      const by = [...(list?.querySelectorAll(".line b") ?? [])].find((b) => b.textContent === who) ?? list;
      if (!by?.isConnected) return; // another page shows by now
      by.scrollIntoView({ block: "nearest" });
      if (p) setTimeout(() => by.isConnected && (cal.birthday = { p, by }), 60); // the scroll is over by then: it would close the card
    });
  });
</script>

<svelte:window onpointerdown={(e) => draft && !(e.target as HTMLElement).closest(".popwrap, .line, .add, .selmenu, .float") && (draft = null)} />

{#snippet named(c: Cal)}
  <input class="calname" value={c.name} aria-label="Name of the calendar {c.name}" maxlength="80" autocomplete="off" onchange={(e) => rename(c, e.currentTarget)} onkeydown={(e) => { if (e.key === "Enter") e.currentTarget.blur(); if (e.key === "Escape") { e.currentTarget.value = c.name; e.currentTarget.blur(); } }} />
{/snippet}

{#snippet del(c: Cal)}
  {#if home.own && !c.primary}<button class="gone" class:ask={sure.key === c.id} aria-label={sure.key === c.id ? `Confirm: delete ${c.name} and its events` : `Delete the calendar ${c.name}`} onclick={() => sure.hit(c.id, () => drop(c))} onblur={() => sure.key === c.id && (sure.key = "")}>{sure.key === c.id ? "Delete it and its events?" : "Delete"}</button>{/if}
{/snippet}

<div class="details" bind:this={root}>
  {#if cardOn()}<Gate why={gate ? cal.phase : cal.offline ? "offline" : ""} cals={cal.all} />{/if}
  <div class="kinds nobar" role="group" aria-label="What the list shows">
    <button aria-pressed={!one} onclick={(e) => choose("", !!e.detail)}>All</button>
    {#each parts as c (c.id)}
      <button class:out={c.on === false} aria-pressed={c === one} aria-label={c.on === false ? `${c.name}, not in the calendar` : undefined} onclick={(e) => choose(c.id, !!e.detail)}><i style:--cal={c.dot.color}></i>{c.name}</button>
    {/each}
    {#if home.own && !gate}
      {#if adding}
        <form class="fresh" onsubmit={add} onfocusout={(e) => { if (!fresher.trim() && !busy && !e.currentTarget.contains(e.relatedTarget as Node)) adding = false; }}>
          <input class="calname box" bind:value={fresher} use:takeFocus placeholder="Its name" aria-label="Name of a new calendar" maxlength="80" autocomplete="off" onkeydown={(e) => { if (e.key === "Escape") { fresher = ""; adding = false; } }} />
          <button class="btn sm" disabled={!fresher.trim() || busy}>Add</button>
        </form>
      {:else}<button onclick={() => (adding = true)}>+ New calendar</button>{/if}
    {/if}
  </div>
  <section class="card" bind:this={list} id={only === "birthdays" ? only : undefined}>
    {#if one || !onPhone()}<header>
      {#if one}
        {#if several(one).length < 2}<Swatches c={one.dot} />{/if}
        <h2>{#if lone(one)}{@render named(lone(one)!)}{:else}{one.name}{/if}</h2>
        {#if one.on !== null}<Switch label="Show {one.name} in the calendar" on={one.on} onchange={one.turn} />{/if}
        <span class="said">{[about(one), one.cals?.length === 1 && !one.cals[0].writable && "read only"].filter(Boolean).join(", ")}</span>
        <span class="acts">
          {#if one.page}<a href={one.page[0]}>{one.page[1]}</a>{/if}
          {#if lone(one)}{@render del(lone(one)!)}{/if}
          <button class="add" onclick={(e) => one.add[1](e.currentTarget)}>+ {one.add[0]}</button>
        </span>
      {:else}
        <div class="acts wheel"><span>Scroll to the next day, week or month</span><Switch label="Scroll through the Calendar" on={prefs.calScroll} onchange={(on) => void setPref("calScroll", on).catch((e) => cal.say(String(e)))} /></div>
      {/if}
    </header>{/if}
    {#if one && several(one).length}
      <ul class="cals">
        {#each several(one) as c (c.id)}
          <li><Swatches {c} />{@render named(c)}{#if !c.primary}<Switch label="Show {c.name}" on={!prefs.calOff.includes(c.id)} onchange={(on) => setCals([c.id], on)} />{/if}{@render del(c)}</li>
        {/each}
      </ul>
    {/if}
    {#if cal.phase === "loading"}
      <Skeleton id="cal-details" lines={8} />
    {:else}
      {#each groups as g (g.name)}
        {#if g.name}<h3>{g.name}</h3>{/if}
        <ul>
          {#each g.rows as r, k (r.key)}
            <li><button class="line" class:planned={r.now} class:off={r.off} style:--cal={r.tone} onclick={(e) => r.go(e.currentTarget.querySelector("b")!)}>
              <span class="date" class:same={!r.now && g.rows[k - 1]?.date === r.date}>{r.date}</span><i></i>
              <span class="what"><b class:serif-i={r.long}>{r.name}</b>{#if r.more}<span>{r.more}</span>{/if}</span>
              {#if !one}<span class="kind">{r.kind}</span>{/if}
              <span class="left">{r.left}</span>
            </button></li>
          {/each}
        </ul>
      {:else}<p class="none">{one ? one.none : "Nothing in the next year."}</p>{/each}
      {#if rows.length > MANY + 1}<button class="more" aria-expanded={long} onclick={() => (long = !long)}>{long ? "Show less" : `${rows.length - MANY} more`}</button>{/if}
    {/if}
  </section>
  {#each draft && spot && cal.phase === "ready" ? [spot] : [] as s (s)}
    <div class="pop-at" style:left="{s.left - 12}px" style:width="{POP + 24}px">
      <EventPopover
        bind:draft={() => draft!, (d) => (draft = d)}
        calendars={make ? [...cal.coloured, make] : cal.coloured}
        readOnly={!!draft?.id && !cal.coloured.find((c) => c.id === draft!.calendar_id)?.writable}
        top={s.top}
        by={() => s.by}
        {cal}
        onsave={keep}
        ondelete={(how) => { const ev = cal.every.find((x) => x.id === draft!.id); draft = null; if (ev) cal.remove(ev, how); }}
        oncancel={() => (draft = null)}
      />
    </div>
  {/each}
</div>
{#each pressed ? [pressed] : [] as p (p)}<Periods {cal} {beside} from={today} to={today} {gate} {onday} card={{ ...p, shut: () => pressed === p && (pressed = null) }} />{/each}

<style>
  .details { position: relative; }
  .kinds { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 16px; }
  .kinds button, .acts > *, .more {
    display: inline-flex; align-items: center; gap: 8px; min-height: 36px; padding: 0 14px; border-radius: 999px; white-space: nowrap;
    font-size: 14px; font-weight: 600; color: var(--ink-soft); text-decoration: none; transition: transform 160ms var(--ease-out), background-color 150ms var(--ease-out);
  }
  .kinds button:active, .acts > :active, .more:active { transform: scale(0.97); }
  .kinds [aria-pressed="true"] { background: var(--soft); color: var(--ink); }
  i { flex: none; width: 10px; height: 10px; border-radius: 50%; background: var(--cal); }
  .kinds .out i { background: none; box-shadow: inset 0 0 0 2px var(--cal); } /* a ring: not in the calendar */
  .card { padding: 14px 14px 16px; }
  header { display: flex; align-items: center; gap: 12px; min-height: 44px; padding: 0 14px; margin-bottom: 20px; }
  header :global(.sw) { margin: 0 -4px 0 -7px; }
  h2 { margin: 0 8px 0 0; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 17px; font-weight: 700; }
  h2:has(.calname) { overflow: visible; } /* a name to type over cuts itself, and its field is 8px wider than the title */
  .said, .none { margin: 0; font-size: 13px; color: var(--ink-soft); }
  /* A name that can be typed over looks like a name until the mouse or the keyboard is on it. */
  .calname { field-sizing: content; min-width: 60px; max-width: min(360px, 100% + 8px); margin-left: -8px; padding: 4px 8px; border: 0; border-radius: 10px; background: none; font: inherit; color: inherit; text-overflow: ellipsis; }
  .calname:hover, .calname:focus, .calname.box { background: var(--field); }
  .fresh { display: flex; gap: 6px; }
  .calname.box { field-sizing: fixed; width: 200px; margin: 0; padding: 0 14px; border-radius: 999px; font-size: 14px; }
  .calname::placeholder { color: var(--ink-soft); }
  .cals { padding: 0 14px 14px; font-size: 14.5px; font-weight: 600; }
  .cals li { display: flex; align-items: center; gap: 12px; min-height: 40px; }
  .cals :global(.sw) { margin-left: -7px; }
  .acts { display: flex; align-items: center; gap: 4px; margin-left: auto; }
  .wheel { gap: 12px; min-width: 0; }
  .wheel > * { padding: 0; }
  .wheel > span { flex: 0 1 auto; min-width: 0; white-space: normal; }
  .gone { color: var(--ink-faint); white-space: nowrap; }
  .gone.ask { color: var(--accent); font-weight: 600; }
  .cals .gone { font-size: 13.5px; padding: 4px 10px; border-radius: 999px; }
  .add { background: var(--hover); color: var(--ink); }
  header + h3, h3:first-child { margin-top: 0; } /* the head has left its room already */
  h3 { margin: 18px 14px 4px; font-size: 13px; font-weight: 600; color: var(--ink-soft); }
  ul { list-style: none; margin: 0; padding: 0; }
  /* One line of the list: its day, a dot in its colour, what it is, whose it is, how far off it is. Only what is on now has a fill. */
  .line {
    display: grid; grid-template-columns: 66px 10px minmax(0, 1fr) minmax(0, 130px) 106px; align-items: baseline; gap: 0 14px;
    width: 100%; min-height: 40px; padding: 8px 14px; border-radius: 14px; text-align: left; font-size: 13.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums;
    transition: transform 160ms var(--ease-out), background-color 150ms var(--ease-out);
  }
  .line:active { transform: scale(0.99); }
  .line.planned { color: var(--ink); }
  .line.off { opacity: 0.7; } /* off in the calendar: it can still be read and changed */
  li + li .planned { margin-top: 6px; }
  .date, .left { white-space: nowrap; }
  .same { opacity: 0; } /* a day says its date once */
  .left { grid-column: -2; text-align: right; }
  .what { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 12px; min-width: 0; }
  .what b { min-width: 0; overflow-wrap: anywhere; font-size: 15px; font-weight: 600; color: var(--ink); }
  .what .serif-i { font-size: 19px; line-height: 1.2; font-weight: 400; }
  .kind { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .none { padding: 8px 14px; }
  .more { margin: 8px 0 0; }
  @media (hover: hover) and (pointer: fine) {
    .line:hover, .kinds button:hover, .acts a:hover, .more:hover { background: var(--hover); color: var(--ink); }
    .line.planned:hover { background: color-mix(in oklab, var(--cal) calc(var(--planned) + 10%), var(--card)); }
    .add:hover { background: var(--soft); }
  }
  .pop-at { position: absolute; top: 0; z-index: 6; height: 0; }
  @media (max-width: 720px) {
    .kinds { flex-wrap: nowrap; overflow-x: auto; overscroll-behavior-x: contain; margin: 0 -12px 10px; padding: 0 12px; }
    .kinds button { flex: none; }
    .kinds button, .acts > *, .more { min-height: 44px; }
    .card { padding: 8px 6px 10px; }
    header { flex-wrap: wrap; gap: 8px; padding: 0 10px; margin-bottom: 14px; }
    .line { grid-template-columns: 66px 10px minmax(0, 1fr) auto; gap: 0 10px; min-height: 44px; padding: 10px; }
    .what:has(+ .kind) { grid-column: 3 / -1; } /* then the last two stand under the name */
    .kind { grid-column: 3; }
    h3 { margin: 14px 10px 2px; }
  }
</style>
